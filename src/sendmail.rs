use laravel::Result;
use laravel::mail::{Email, SentMessage, Transport};
use laravel::process::Process;
use laravel::time::ToSpan;

pub(crate) struct Sendmail;

impl Transport for Sendmail {
    async fn send(&self, email: &Email) -> Result<SentMessage> {
        let recipients = email.to().iter().chain(email.cc()).chain(email.bcc());
        Process::new(
            ["sendmail", "-i", "-f", email.from().email(), "--"]
                .into_iter()
                .chain(recipients.map(|address| address.email())),
        )
        .timeout(5.seconds())
        .input(email.to_mime().await?)
        .run()
        .await?
        .ensure_successful()?;
        Ok(SentMessage::new(email.id()))
    }
}

import { useRef, useState } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { Text } from "@/components/ui/text"

import { styles } from "./editor.styles"

interface SpeechOptions {
  langs: string[]
  processLocally: true
}

type SpeechAvailability =
  | "available"
  | "downloadable"
  | "downloading"
  | "unavailable"

interface LocalRecognition {
  lang: string
  processLocally: boolean
  onresult:
    | ((event: Event & { results: SpeechRecognitionResultList }) => void)
    | null
  onerror: ((event: Event & { error: string }) => void) | null
  onend: (() => void) | null
  start: () => void
  abort: () => void
}

interface LocalRecognitionConstructor {
  new (): LocalRecognition
  prototype: LocalRecognition
  available?: (options: SpeechOptions) => Promise<SpeechAvailability>
  install?: (options: SpeechOptions) => Promise<boolean>
}

function recognitionConstructor() {
  const browser: Window & { SpeechRecognition?: LocalRecognitionConstructor } =
    window

  const speech = browser.SpeechRecognition

  return speech && Reflect.has(speech.prototype, "processLocally")
    ? speech
    : undefined
}

interface Capture {
  recognition?: LocalRecognition
}

interface DictationStatus {
  phase: "idle" | "checking" | "preparing" | "listening"
  message: string
  transcript?: string
}

export function TaskDictation({
  disabled,
  onUse,
}: {
  disabled: boolean
  onUse: (text: string) => void
}) {
  const capture = useRef<Capture | undefined>(undefined)

  const [status, setStatus] = useState<DictationStatus>({
    phase: "idle",
    message: "",
  })

  const { phase, message, transcript } = status

  const [attach] = useState(
    () =>
      function attachControl(element: HTMLElement | null) {
        if (!element) return

        return () => {
          const session = capture.current
          capture.current = undefined
          session?.recognition?.abort()
        }
      },
  )

  function stop(message: string, transcript?: string) {
    const session = capture.current
    capture.current = undefined
    session?.recognition?.abort()
    setStatus({ phase: "idle", message, transcript })
  }

  async function dictate() {
    const speech = recognitionConstructor()

    if (!speech?.available || !speech.install) {
      stop(
        "This browser does not support on-device dictation. Type the task name instead.",
      )

      return
    }

    const session: Capture = {}
    capture.current = session
    setStatus({ phase: "checking", message: "Check on-device dictation…" })

    try {
      const options: SpeechOptions = {
        langs: [navigator.language],
        processLocally: true,
      }

      const availability = await speech.available(options)

      if (capture.current !== session) return

      if (availability === "unavailable") {
        stop("On-device dictation is not available for your browser language.")

        return
      }

      if (availability !== "available") {
        setStatus({
          phase: "preparing",
          message: "Download the browser language pack…",
        })
        const installed = await speech.install(options)

        if (capture.current !== session) return

        stop(
          installed
            ? "Language pack ready. Select Dictate again."
            : "Could not prepare on-device dictation.",
        )

        return
      }

      const recognition = new speech()
      recognition.lang = options.langs[0]
      recognition.processLocally = true
      session.recognition = recognition
      recognition.onresult = (event) => {
        if (capture.current !== session) return

        const text = event.results[0]?.[0]?.transcript.trim()

        if (!text || text.length > 255) {
          stop("Dictate a task name with 1 to 255 characters.")

          return
        }

        stop("Check the dictated text before you use it.", text)
      }

      recognition.onerror = (event) => {
        if (capture.current !== session) return
        stop(
          event.error === "not-allowed"
            ? "Microphone access was denied."
            : "Could not recognize speech on this device.",
        )
      }

      recognition.onend = () => {
        if (capture.current === session)
          stop("No speech recognized. Try again or type the task name.")
      }

      setStatus({ phase: "listening", message: "Listening on this device…" })
      recognition.start()
    } catch {
      if (capture.current === session)
        stop("Could not start on-device dictation.")
    }
  }

  return (
    <Box ref={attach} xstyle={styles.field}>
      <Box>
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={disabled}
          onClick={() => {
            if (capture.current) stop("Dictation canceled.")
            else void dictate()
          }}
        >
          {phase === "idle" ? "Dictate" : "Cancel dictation"}
        </Button>
      </Box>
      <Text role="status" size="small" tone="muted" xstyle={styles.wrap}>
        {message}
      </Text>
      {transcript && (
        <Box xstyle={styles.field}>
          <Text size="small" xstyle={styles.wrap}>
            {transcript}
          </Text>
          <Box>
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={disabled}
              onClick={() => {
                onUse(transcript)
                stop("You can edit the dictated task name.")
              }}
            >
              Use dictated text
            </Button>
          </Box>
        </Box>
      )}
    </Box>
  )
}

import { useSyncExternalStore } from "react"

import { Box } from "@/components/ui/box"
import { Button } from "@/components/ui/button"
import { HStack } from "@/components/ui/hstack"
import { Text } from "@/components/ui/text"
import { useBrowserReady } from "@/hooks/use-browser-ready"
import {
  analyticsChoice,
  analyticsEnabled,
  analyticsPrivacyUrl,
  setAnalyticsChoice,
  subscribeAnalytics,
} from "@/lib/analytics"

function serverChoice() {
  return "undecided" as const
}

export function AnalyticsConsent() {
  const ready = useBrowserReady()

  const choice = useSyncExternalStore(
    subscribeAnalytics,
    analyticsChoice,
    serverChoice,
  )

  if (!ready || !analyticsEnabled) return null

  return (
    <Box render={<aside />} aria-label="Analytics preferences">
      {choice === "undecided" ? (
        <>
          <Text>
            Allow optional workspace analytics? We send screen categories and
            task creation and completion events, not task details or URLs. Read
            our <a href={analyticsPrivacyUrl}>privacy notice</a>.
          </Text>
          <HStack>
            <Button onClick={() => setAnalyticsChoice("accepted")}>
              Allow analytics
            </Button>
            <Button
              variant="outline"
              onClick={() => setAnalyticsChoice("rejected")}
            >
              Reject analytics
            </Button>
          </HStack>
        </>
      ) : choice === "accepted" ? (
        <Button
          variant="outline"
          onClick={() => setAnalyticsChoice("rejected")}
        >
          Withdraw analytics consent
        </Button>
      ) : (
        <Button
          variant="outline"
          onClick={() => setAnalyticsChoice("accepted")}
        >
          Allow analytics
        </Button>
      )}
    </Box>
  )
}

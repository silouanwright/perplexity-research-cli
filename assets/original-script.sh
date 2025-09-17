#!/bin/bash

# Perplexity Research - Truly Optimal (No Disruption)
# Accept that new tab will be active in Edge, but avoid ALL visual disruption

query="$*"

if [ -z "$query" ]; then
    echo "Usage: perplexity-research \"your research query\""
    exit 1
fi

# URL encode the query
encoded_query=$(printf '%s' "$query" | python3 -c "import sys, urllib.parse; print(urllib.parse.quote(sys.stdin.read()))")

echo "🔍 Query: $query"
echo "🔬 Opening Perplexity Research..."

# Cache current app first
CURRENT_APP=$(osascript -e 'tell application "System Events" to get name of first application process whose frontmost is true')

# Handle known process names
if [ "$CURRENT_APP" = "stable" ]; then
    CURRENT_APP="Warp"
fi

echo "📱 Current app: $CURRENT_APP"

# Create tab and immediately return to cached app (no background tab control)
osascript \
  -e "tell application \"Microsoft Edge\" to tell front window to make new tab with properties {URL:\"https://www.perplexity.ai?research_query=$encoded_query\"}" \
  -e "tell application \"$CURRENT_APP\" to activate"

echo "✅ Research running"
echo "💡 Back in $CURRENT_APP!"
echo "📌 Tab created and research running"
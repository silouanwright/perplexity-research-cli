// Background script for handling tab operations

// Listen for messages to open tabs in background
chrome.runtime.onMessage.addListener((request, sender, sendResponse) => {
  if (request.action === 'openBackgroundTab') {
    // Create a new tab in the background
    chrome.tabs.create({
      url: request.url,
      active: false  // This keeps the tab in the background
    }, (tab) => {
      console.log('Background tab created:', tab.id);
      sendResponse({ success: true, tabId: tab.id });
    });
    return true; // Required for async response
  }
});

// Optional: Listen for external messages (from shell scripts via Native Messaging)
chrome.runtime.onMessageExternal.addListener((request, sender, sendResponse) => {
  if (request.action === 'openPerplexityResearch') {
    const url = `https://www.perplexity.ai?research_query=${encodeURIComponent(request.query)}`;

    chrome.tabs.create({
      url: url,
      active: request.background ? false : true
    }, (tab) => {
      console.log(`Tab created (background: ${request.background}):`, tab.id);
      sendResponse({ success: true, tabId: tab.id });
    });
    return true;
  }
});
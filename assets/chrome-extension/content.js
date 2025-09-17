// Perplexity Research Mode Auto-Selector
// Handles custom research_query parameter for proper sequencing

// Function to handle the research flow
function handleResearchMode() {
  const urlParams = new URLSearchParams(window.location.search);
  const researchQuery = urlParams.get('research_query');
  const standardQuery = urlParams.get('q');

  // If there's a custom research_query parameter
  if (researchQuery) {
    console.log('🎯 Research query detected:', researchQuery);

    // Step 1: Wait for page to load
    setTimeout(() => {
      // Step 2: Click Research mode
      const researchButton = document.querySelector('button[value="research"][aria-label="Research"]');

      if (researchButton && researchButton.getAttribute('aria-checked') !== 'true') {
        console.log('🔬 Activating Research mode...');
        researchButton.click();

        // Step 3: After Research mode is active, insert the query
        setTimeout(() => {
          console.log('🔍 Searching for input elements...');

          // Debug: Log all textareas on the page
          const allTextareas = document.querySelectorAll('textarea');
          console.log(`Found ${allTextareas.length} textarea elements:`);
          allTextareas.forEach((ta, index) => {
            console.log(`  Textarea ${index}:`, {
              placeholder: ta.placeholder,
              className: ta.className,
              id: ta.id,
              value: ta.value,
              visible: ta.offsetParent !== null
            });
          });

          // Debug: Log all inputs
          const allInputs = document.querySelectorAll('input');
          console.log(`Found ${allInputs.length} input elements:`);
          allInputs.forEach((input, index) => {
            if (input.type === 'text' || input.type === 'search') {
              console.log(`  Input ${index}:`, {
                type: input.type,
                placeholder: input.placeholder,
                className: input.className,
                id: input.id,
                visible: input.offsetParent !== null
              });
            }
          });

          // Debug: Check for contenteditable divs
          const editableDivs = document.querySelectorAll('div[contenteditable="true"]');
          console.log(`Found ${editableDivs.length} contenteditable divs`);
          editableDivs.forEach((div, index) => {
            console.log(`  Editable div ${index}:`, {
              className: div.className,
              id: div.id,
              textContent: div.textContent.substring(0, 50)
            });
          });

          // Try multiple selectors for the search input
          const selectors = [
            'textarea[placeholder*="Ask"]',
            'textarea[placeholder*="Search"]',
            'textarea[placeholder*="anything"]',
            'textarea.grow-wrap',
            'textarea',
            'div[contenteditable="true"]',
            'input[type="search"]',
            'input[type="text"]'
          ];

          let searchInput = null;
          for (const selector of selectors) {
            searchInput = document.querySelector(selector);
            if (searchInput) {
              console.log('📝 Found input with selector:', selector);
              break;
            }
          }

          if (searchInput) {
            console.log('📝 Inserting query into', searchInput);
            searchInput.focus();
            searchInput.click();

            const decodedQuery = decodeURIComponent(researchQuery);

            // Handle contenteditable divs differently
            if (searchInput.hasAttribute('contenteditable')) {
              console.log('Using contenteditable approach');
              searchInput.textContent = decodedQuery;
              searchInput.innerHTML = decodedQuery;

              // Trigger input event for contenteditable
              const inputEvent = new InputEvent('input', {
                bubbles: true,
                cancelable: true,
                data: decodedQuery
              });
              searchInput.dispatchEvent(inputEvent);
            } else {
              // Regular input/textarea handling
              console.log('Using regular input approach');

              // Clear existing value first
              searchInput.value = '';

              // For React components, we need to update the value property directly
              const nativeInputValueSetter = Object.getOwnPropertyDescriptor(
                searchInput.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype,
                'value'
              ).set;

              nativeInputValueSetter.call(searchInput, decodedQuery);

              // Dispatch multiple events to ensure React registers the change
              const inputEvent = new Event('input', { bubbles: true, cancelable: true });
              searchInput.dispatchEvent(inputEvent);

              const changeEvent = new Event('change', { bubbles: true, cancelable: true });
              searchInput.dispatchEvent(changeEvent);
            }

            console.log('✅ Query inserted:', decodedQuery);

            // Auto-submit the search
            setTimeout(() => {
              console.log('🚀 Auto-submitting search...');

              // For contenteditable divs, we need to simulate Enter key
              const enterEvent = new KeyboardEvent('keydown', {
                key: 'Enter',
                code: 'Enter',
                keyCode: 13,
                which: 13,
                bubbles: true,
                cancelable: true
              });
              searchInput.dispatchEvent(enterEvent);

              // Also try looking for a submit button
              const submitButton = document.querySelector('button[type="submit"], button[aria-label*="Send"], button[aria-label*="Submit"], button svg[data-icon="arrow-right"]')?.closest('button');
              if (submitButton) {
                console.log('Found submit button, clicking it');
                submitButton.click();
              }
            }, 500);
          } else {
            console.error('❌ Could not find search input');
          }
        }, 1500); // Increased delay to ensure Research mode is fully active
      } else {
        console.log('✅ Research mode already active');
        // Still insert the query if Research is already selected
        const searchInput = document.querySelector('textarea, input[type="search"], input[type="text"]');
        if (searchInput && researchQuery) {
          searchInput.value = decodeURIComponent(researchQuery);
          searchInput.focus();
        }
      }
    }, 1000);
  }
  // Handle standard query parameter (backwards compatibility)
  else if (standardQuery) {
    // Original behavior for standard ?q= parameter
    setTimeout(() => {
      const researchButton = document.querySelector('button[value="research"][aria-label="Research"]');
      if (researchButton && researchButton.getAttribute('aria-checked') !== 'true') {
        researchButton.click();
      }

      // Stop any auto-search
      setTimeout(() => {
        const stopButton = document.querySelector('button[aria-label="Stop"]');
        if (stopButton) {
          stopButton.click();
          console.log('⏹ Stopped auto-search');
        }
      }, 1500);
    }, 1000);
  }
  // No query - just activate Research mode
  else {
    setTimeout(() => {
      const researchButton = document.querySelector('button[value="research"][aria-label="Research"]');
      if (researchButton && researchButton.getAttribute('aria-checked') !== 'true') {
        console.log('🔬 Activating Research mode (no query)...');
        researchButton.click();
      }
    }, 1000);
  }
}

// Run when page loads
handleResearchMode();

// Also run when navigating within the SPA
let lastUrl = location.href;
new MutationObserver(() => {
  const url = location.href;
  if (url !== lastUrl) {
    lastUrl = url;
    handleResearchMode();
  }
}).observe(document, {subtree: true, childList: true});

// Listen for custom events from our script
window.addEventListener('message', (event) => {
  if (event.data.type === 'ACTIVATE_RESEARCH_MODE') {
    handleResearchMode();
  }
});
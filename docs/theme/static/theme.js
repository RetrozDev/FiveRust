/* ==========================================================================
   FiveRust Documentation - Theme JavaScript
   ========================================================================== */

(function() {
  'use strict';
  
  // ==========================================================================
  // Theme Management
  // ==========================================================================
  
  const THEME_KEY = 'fiverust-theme';
  const THEME_ATTR = 'data-theme';
  
  function getInitialTheme() {
    const saved = localStorage.getItem(THEME_KEY);
    if (saved) return saved;
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }
  
  function applyTheme(theme) {
    document.documentElement.setAttribute(THEME_ATTR, theme);
    document.body.classList.remove('theme-light', 'theme-dark');
    document.body.classList.add('theme-' + theme);
    localStorage.setItem(THEME_KEY, theme);
    
    const toggle = document.querySelector('.theme-toggle');
    if (toggle) {
      toggle.setAttribute('aria-pressed', theme === 'dark');
    }
  }
  
  function toggleTheme() {
    const current = document.documentElement.getAttribute(THEME_ATTR) || 'light';
    const next = current === 'dark' ? 'light' : 'dark';
    applyTheme(next);
  }
  
  // Initialize theme immediately
  applyTheme(getInitialTheme());
  
  // Listen for system theme changes
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (e) => {
    if (!localStorage.getItem(THEME_KEY)) {
      applyTheme(e.matches ? 'dark' : 'light');
    }
  });
  
  // ==========================================================================
  // Mobile Menu
  // ==========================================================================
  
  function initMobileMenu() {
    const toggle = document.querySelector('.menu-toggle');
    const sidebar = document.querySelector('.sidebar');
    const overlay = document.querySelector('.sidebar-overlay');
    
    if (!toggle || !sidebar || !overlay) return;
    
    function openMenu() {
      sidebar.classList.add('open');
      overlay.classList.add('visible');
      toggle.setAttribute('aria-expanded', 'true');
      document.body.style.overflow = 'hidden';
    }
    
    function closeMenu() {
      sidebar.classList.remove('open');
      overlay.classList.remove('visible');
      toggle.setAttribute('aria-expanded', 'false');
      document.body.style.overflow = '';
    }
    
    toggle.addEventListener('click', () => {
      if (sidebar.classList.contains('open')) {
        closeMenu();
      } else {
        openMenu();
      }
    });
    
    overlay.addEventListener('click', closeMenu);
    
    // Close on escape
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && sidebar.classList.contains('open')) {
        closeMenu();
      }
    });
    
    // Close on link click
    sidebar.addEventListener('click', (e) => {
      if (e.target.matches('.sidebar-link')) {
        closeMenu();
      }
    });
    
    // Close on resize
    window.addEventListener('resize', () => {
      if (window.innerWidth > 768 && sidebar.classList.contains('open')) {
        closeMenu();
      }
    });
  }
  
  // ==========================================================================
  // Search Enhancement
  // ==========================================================================
  
  function initSearch() {
    const input = document.getElementById('search-input');
    const results = document.getElementById('search-results');
    
    if (!input || !results) return;
    
    let debounceTimer;
    let selectedIndex = -1;
    
    input.addEventListener('input', () => {
      clearTimeout(debounceTimer);
      debounceTimer = setTimeout(() => {
        const query = input.value.trim();
        if (query.length < 2) {
          results.innerHTML = '';
          return;
        }
        // mdBook's search.js handles the actual search
        // We just enhance the UX
      }, 150);
    });
    
    input.addEventListener('keydown', (e) => {
      const items = results.querySelectorAll('[role="option"]');
      if (!items.length) return;
      
      switch (e.key) {
        case 'ArrowDown':
          e.preventDefault();
          selectedIndex = Math.min(selectedIndex + 1, items.length - 1);
          updateSelection(items);
          break;
        case 'ArrowUp':
          e.preventDefault();
          selectedIndex = Math.max(selectedIndex - 1, -1);
          updateSelection(items);
          break;
        case 'Enter':
          if (selectedIndex >= 0) {
            e.preventDefault();
            items[selectedIndex].click();
          }
          break;
        case 'Escape':
          results.innerHTML = '';
          input.blur();
          break;
      }
    });
    
    function updateSelection(items) {
      items.forEach((item, i) => {
        item.setAttribute('aria-selected', i === selectedIndex);
        if (i === selectedIndex) {
          item.scrollIntoView({ block: 'nearest' });
        }
      });
    }
    
    // Close results on outside click
    document.addEventListener('click', (e) => {
      if (!input.contains(e.target) && !results.contains(e.target)) {
        results.innerHTML = '';
      }
    });
  }
  
  // ==========================================================================
  // Code Copy Buttons
  // ==========================================================================
  
  function initCodeCopy() {
    // mdBook includes clipboard.min.js, we just enhance it
    document.addEventListener('click', (e) => {
      const btn = e.target.closest('.copy-btn');
      if (!btn) return;
      
      const pre = btn.closest('pre');
      if (!pre) return;
      
      const code = pre.querySelector('code');
      if (!code) return;
      
      navigator.clipboard.writeText(code.textContent).then(() => {
        btn.classList.add('copied');
        btn.querySelector('span').textContent = 'Copied!';
        setTimeout(() => {
          btn.classList.remove('copied');
          btn.querySelector('span').textContent = 'Copy';
        }, 2000);
      }).catch(() => {
        btn.textContent = 'Failed';
        setTimeout(() => {
          btn.textContent = 'Copy';
        }, 2000);
      });
    });
  }
  
  // ==========================================================================
  // Tabs
  // ==========================================================================
  
  function initTabs() {
    document.addEventListener('click', (e) => {
      const btn = e.target.closest('.tab-btn');
      if (!btn) return;
      
      const nav = btn.closest('.tab-nav');
      if (!nav) return;
      
      const tabs = nav.closest('.tabs');
      if (!tabs) return;
      
      // Update buttons
      nav.querySelectorAll('.tab-btn').forEach(b => b.classList.remove('active'));
      btn.classList.add('active');
      
      // Update panels
      const target = btn.getAttribute('data-tab');
      tabs.querySelectorAll('.tab-panel').forEach(panel => {
        panel.classList.toggle('active', panel.id === target);
      });
    });
    
    // Keyboard navigation
    document.addEventListener('keydown', (e) => {
      if (!e.target.matches('.tab-btn')) return;
      
      const nav = e.target.closest('.tab-nav');
      const buttons = Array.from(nav.querySelectorAll('.tab-btn'));
      const index = buttons.indexOf(e.target);
      
      let nextIndex;
      switch (e.key) {
        case 'ArrowRight':
          e.preventDefault();
          nextIndex = (index + 1) % buttons.length;
          buttons[nextIndex].focus();
          buttons[nextIndex].click();
          break;
        case 'ArrowLeft':
          e.preventDefault();
          nextIndex = (index - 1 + buttons.length) % buttons.length;
          buttons[nextIndex].focus();
          buttons[nextIndex].click();
          break;
        case 'Home':
          e.preventDefault();
          buttons[0].focus();
          buttons[0].click();
          break;
        case 'End':
          e.preventDefault();
          buttons[buttons.length - 1].focus();
          buttons[buttons.length - 1].click();
          break;
      }
    });
  }
  
  // ==========================================================================
  // Version Dropdown
  // ==========================================================================
  
  function initVersionDropdown() {
    const selector = document.querySelector('.version-selector');
    if (!selector) return;
    
    // Close on outside click
    document.addEventListener('click', (e) => {
      if (!selector.contains(e.target)) {
        const btn = selector.querySelector('.version-btn');
        if (btn) btn.setAttribute('aria-expanded', 'false');
      }
    });
    
    // Keyboard support
    selector.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        const btn = selector.querySelector('.version-btn');
        if (btn) {
          btn.setAttribute('aria-expanded', 'false');
          btn.focus();
        }
      }
    });
  }
  
  // ==========================================================================
  // Active Sidebar Link
  // ==========================================================================
  
  function initActiveLink() {
    const currentPath = window.location.pathname;
    const links = document.querySelectorAll('.sidebar-link');
    
    links.forEach(link => {
      const href = link.getAttribute('href');
      if (href && currentPath === href || currentPath.startsWith(href.replace(/\.html$/, '') + '/')) {
        link.classList.add('active');
        link.setAttribute('aria-current', 'page');
      }
    });
  }
  
  // ==========================================================================
  // Smooth Scroll Offset
  // ==========================================================================
  
  function initSmoothScroll() {
    document.addEventListener('click', (e) => {
      const link = e.target.closest('a[href^="#"]');
      if (!link) return;
      
      const targetId = link.getAttribute('href').slice(1);
      const target = document.getElementById(targetId);
      if (!target) return;
      
      e.preventDefault();
      
      const headerHeight = document.querySelector('.site-header').offsetHeight;
      const targetPosition = target.getBoundingClientRect().top + window.pageYOffset - headerHeight - 24;
      
      window.scrollTo({
        top: targetPosition,
        behavior: 'smooth'
      });
      
      // Update URL without scrolling
      history.pushState(null, '', '#' + targetId);
      
      // Focus for accessibility
      target.setAttribute('tabindex', '-1');
      target.focus({ preventScroll: true });
    });
  }
  
  // ==========================================================================
  // Keyboard Shortcuts
  // ==========================================================================
  
  function initKeyboardShortcuts() {
    document.addEventListener('keydown', (e) => {
      // Ctrl/Cmd + K for search
      if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
        e.preventDefault();
        const input = document.getElementById('search-input');
        if (input) {
          input.focus();
          input.select();
        }
      }
      
      // Escape to close search
      if (e.key === 'Escape') {
        const input = document.getElementById('search-input');
        if (input && document.activeElement === input) {
          input.blur();
          const results = document.getElementById('search-results');
          if (results) results.innerHTML = '';
        }
      }
      
      // / for search (when not in input)
      if (e.key === '/' && !['INPUT', 'TEXTAREA'].includes(document.activeElement.tagName)) {
        e.preventDefault();
        const input = document.getElementById('search-input');
        if (input) {
          input.focus();
        }
      }
    });
  }
  
  // ==========================================================================
  // Table of Contents Highlight
  // ==========================================================================
  
  function initTocHighlight() {
    const tocLinks = document.querySelectorAll('.sidebar-link');
    if (!tocLinks.length) return;
    
    const headings = Array.from(document.querySelectorAll('.page-content h2, .page-content h3'));
    if (!headings.length) return;
    
    const observer = new IntersectionObserver((entries) => {
      entries.forEach(entry => {
        if (entry.isIntersecting) {
          const id = entry.target.id;
          tocLinks.forEach(link => {
            const href = link.getAttribute('href');
            if (href && href.includes('#' + id)) {
              link.classList.add('active');
              link.setAttribute('aria-current', 'page');
            } else {
              link.classList.remove('active');
              link.removeAttribute('aria-current');
            }
          });
        }
      });
    }, {
      rootMargin: '-80px 0px -80% 0px',
      threshold: 0
    });
    
    headings.forEach(h => observer.observe(h));
  }
  
  // ==========================================================================
  // Initialize All
  // ==========================================================================
  
  function init() {
    // Wait for DOM
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', init);
      return;
    }
    
    initMobileMenu();
    initSearch();
    initCodeCopy();
    initTabs();
    initVersionDropdown();
    initActiveLink();
    initSmoothScroll();
    initKeyboardShortcuts();
    initTocHighlight();
    
    // Theme toggle
    const themeToggle = document.querySelector('.theme-toggle');
    if (themeToggle) {
      themeToggle.addEventListener('click', toggleTheme);
    }
  }
  
  init();
})();
/* ==========================================================================
   FiveRust docs – small progressive enhancements
   (mdBook's own book.js still drives sidebar, search, themes and clipboard)
   ========================================================================== */
(function () {
    'use strict';

    function ready(fn) {
        if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', fn);
        else fn();
    }

    ready(function () {
        var root = (typeof path_to_root === 'string') ? path_to_root : '';

        /* ---- Top navigation: highlight current section ------------------- */
        var path = window.location.pathname;
        document.querySelectorAll('.top-nav a[data-section]').forEach(function (a) {
            if (path.indexOf('/' + a.dataset.section + '/') !== -1) a.classList.add('current');
        });

        /* ---- Search overlay: click on the backdrop closes it ------------- */
        var wrapper = document.getElementById('search-wrapper');
        var toggle = document.getElementById('search-toggle');
        if (wrapper && toggle) {
            wrapper.addEventListener('mousedown', function (e) {
                if (e.target === wrapper) toggle.click();
            });
        }

        /* ---- "On this page" rail with scroll-spy ------------------------- */
        var rail = document.querySelector('.page-toc');
        var main = document.querySelector('.content main');
        if (rail && main && !main.querySelector('.hero')) {
            var heads = Array.prototype.slice.call(main.querySelectorAll('h2, h3'))
                .filter(function (h) { return h.id; });
            if (heads.length >= 2) {
                var html = '<h4>On this page</h4><ul>';
                heads.forEach(function (h) {
                    var label = h.textContent.replace(/#$/, '').trim();
                    html += '<li class="' + h.tagName.toLowerCase() + '"><a href="#' + h.id + '"></a></li>';
                });
                html += '</ul>';
                rail.innerHTML = html;
                var links = rail.querySelectorAll('a');
                heads.forEach(function (h, i) {
                    links[i].textContent = h.textContent.replace(/#$/, '').trim();
                });
                rail.classList.add('has-items');

                var current = null;
                function spy() {
                    var offset = 110, idx = 0;
                    for (var i = 0; i < heads.length; i++) {
                        if (heads[i].getBoundingClientRect().top - offset <= 0) idx = i; else break;
                    }
                    if (window.innerHeight + window.scrollY >= document.body.scrollHeight - 4) idx = heads.length - 1;
                    if (current !== idx) {
                        if (current !== null) links[current].classList.remove('active');
                        links[idx].classList.add('active');
                        current = idx;
                    }
                }
                var ticking = false;
                window.addEventListener('scroll', function () {
                    if (!ticking) { ticking = true; requestAnimationFrame(function () { spy(); ticking = false; }); }
                }, { passive: true });
                spy();
            }
        }

        /* ---- Copy chip on the landing page -------------------------------- */
        document.querySelectorAll('.hero-install button').forEach(function (btn) {
            btn.addEventListener('click', function () {
                var code = btn.parentElement.querySelector('code');
                if (!code || !navigator.clipboard) return;
                navigator.clipboard.writeText(code.textContent.trim()).then(function () {
                    var old = btn.textContent;
                    btn.textContent = 'Copied!';
                    btn.classList.add('copied');
                    setTimeout(function () { btn.textContent = old; btn.classList.remove('copied'); }, 1600);
                });
            });
        });

        /* ---- Cursor-following glow on feature cards ----------------------- */
        document.querySelectorAll('.feature').forEach(function (card) {
            card.addEventListener('pointermove', function (e) {
                var r = card.getBoundingClientRect();
                card.style.setProperty('--mx', (e.clientX - r.left) + 'px');
                card.style.setProperty('--my', (e.clientY - r.top) + 'px');
            });
        });
    });
})();

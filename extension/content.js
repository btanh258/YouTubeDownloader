"use strict";
(() => {
    const icons = {
        download: "M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4",
        arrow: "m6 9 6 6 6-6",
        video: "M3 5h18v14H3z M10 9l5 3-5 3z",
        audio: "M4 10v4m4-8v12m4-15v18m4-15v12m4-8v4",
        list: "M3 6h17M3 12h9M3 18h9m4-7 6 4-6 4z",
        copy: "M8 8h12v13H8zM4 16V3h12",
        settings: "M3 7h5m4 0h9M3 17h10m4 0h4M8 5h4v4H8zm5 10h4v4h-4z"
    };
    const style = `
        :host{all:initial;display:inline-flex;flex:none;align-items:center;margin-right:8px!important;
          font:500 14px/1.35 Roboto,"Segoe UI",sans-serif;color:var(--yt-spec-text-primary,#181818);
          --surface:var(--yt-spec-menu-background,#fff);--soft:var(--yt-spec-badge-chip-background,rgba(0,0,0,.07));
          --hover:var(--yt-spec-10-percent-layer,rgba(0,0,0,.13));--accent:#b93426}
        :host-context(html[dark]){--surface:#282828;--soft:#303030;--hover:#464646;--accent:#ff9587;color:#fafafa}
        button{box-sizing:border-box;border:0;color:inherit;font:inherit;background:var(--soft);display:flex;
          align-items:center;justify-content:center;gap:7px;cursor:pointer;height:36px;padding:0 13px;white-space:nowrap}
        button:hover{background:var(--hover)}button:focus-visible{outline:2px solid var(--accent);outline-offset:-3px}
        svg{width:19px;height:19px;flex:none} .main{border-radius:20px 0 0 20px;padding-right:10px}
        .main svg{color:var(--accent)}.more{border-radius:0 20px 20px 0;padding:0 9px 0 6px;border-left:1px solid var(--hover)}
        .more svg{width:16px}
        :host([data-kind=playlist]){display:flex;margin:12px 0!important;width:100%;color:#171717;--soft:#fff;--hover:#e9e9e9;--accent:#b93426}
        :host([data-kind=playlist]) .main{flex:1}
        :host([data-kind=shorts]){margin:6px 0!important;flex-direction:column}
        :host([data-kind=shorts]) .main{border-radius:50%;width:48px;height:48px;padding:0}
        :host([data-kind=shorts]) .main svg{width:23px;height:23px}
        :host([data-kind=shorts]) .more{border:0;background:transparent;padding:0 4px;height:24px;font-size:12px;gap:1px}
        :host([data-kind=thumb]){position:fixed;z-index:2147483646;margin:0!important}
        :host([data-kind=thumb]) button{width:34px;height:34px;border-radius:10px;background:#121212dc;color:white;padding:0}
        :host([data-kind=thumb]) button:hover{background:#b93426}
        [popover]{position:fixed;inset:auto;margin:0;padding:6px;border:1px solid var(--hover);border-radius:14px;
          background:var(--surface);color:var(--yt-spec-text-primary,#191919);font:400 14px/1.4 Roboto,"Segoe UI",sans-serif;
          box-shadow:0 6px 22px #0003;max-height:calc(100vh - 32px)}
        :host-context(html[dark]) [popover]{background:#282828;color:#fff}
        [popover] button{background:transparent;justify-content:flex-start;gap:13px;width:100%;border-radius:9px;height:40px}
        [popover] button:hover{background:var(--hover)}
        hr{border:0;border-top:1px solid var(--hover);margin:5px}
        [role=status]{position:fixed;bottom:22px;right:22px;background:#202020;color:#fff;font:14px/1.5 "Segoe UI",sans-serif;
          box-shadow:0 5px 16px #0003;border-radius:12px;padding:13px 18px;max-width:min(325px,78vw);z-index:2147483647}
        @media(max-width:1150px){:host([data-kind=video]) .main span{display:none}}
    `;
    function host(kind) {
        const el = document.createElement("div");
        el.dataset.kind = kind;
        const shadow = el.attachShadow({mode:"open"});
        const css = document.createElement("style");
        css.textContent = style;
        shadow.append(css);
        return el;
    }
    function button(icon, label, click, text = label) {
        const b = document.createElement("button");
        b.type = "button";
        b.title = label;
        b.setAttribute("aria-label", label);
        const ns = "http://www.w3.org/2000/svg";
        const svg = document.createElementNS(ns, "svg");
        for (const [k,v] of Object.entries({viewBox:"0 0 24 24", fill:"none", stroke:"currentColor",
            "stroke-width":"1.8", "stroke-linejoin":"round", "stroke-linecap":"round", "aria-hidden":"true"})) svg.setAttribute(k,v);
        const path = document.createElementNS(ns,"path");
        path.setAttribute("d",icons[icon]);
        svg.append(path);
        if (text) {
            const span = document.createElement("span");
            span.textContent = text;
            b.append(span);
        }
        if (icon === "arrow") b.append(svg); else b.prepend(svg);
        b.addEventListener("click", e => {
            e.preventDefault();
            e.stopPropagation();
            if (e.isTrusted) click();
        });
        return b;
    }
    let toast, timer;
    function notify(message) {
        toast?.remove();
        clearTimeout(timer);
        toast = host("toast");
        const note = document.createElement("div");
        note.setAttribute("role","status");
        note.textContent = message;
        toast.shadowRoot.append(note);
        document.body.append(toast);
        timer = setTimeout(() => toast.remove(), 4600);
    }
    let options;
    YTDL.settings().then(value => { options = value; });
    chrome.storage.onChanged.addListener((changes, area) => {
        if (area === "local" && options) {
            for (const k of Object.keys(options)) if (changes[k]) options[k] = changes[k].newValue;
        }
    });

    function send(item, format, playlist = false) {
        if (!item || !options || !chrome.runtime.id) {
            notify("Hãy tải lại trang YouTube để dùng tiện ích mới.");
            return;
        }
        if (YTDL.launch(item, { ...options, format: format || "mp4" }, playlist)) notify("Đang mở YouTube Downloader. " + YTDL.help);
    }

    function controls(kind) {
        const el = host(kind);
        el.id = "btn-yt-dl-custom";
        const current = () => YTDL.media(location.href);
        const shorts = kind === "shorts";
        const main = button("download", kind === "playlist" ? "Xem playlist" : "Tải xuống",
            () => send(current()), shorts ? "" : undefined);
        main.className = "main";
        const menu = document.createElement("div");
        menu.popover = "auto";
        const more = button("arrow","Tùy chọn tải", () => {
            if (menu.matches(":popover-open")) return menu.hidePopover();
            const item = current();
            if (!item) return;
            const choice = (icon, label, handler) => button(icon,label,() => {
                menu.hidePopover();
                handler();
            });
            menu.replaceChildren(
                choice("video", item.video ? "Tải video MP4" : "Xem playlist MP4", () => send(item,"mp4")),
                choice("audio", item.video ? "Tải âm thanh MP3" : "Xem playlist MP3", () => send(item,"mp3"))
            );
            if (item.video && item.playlist) menu.append(choice("list","Xem playlist",() => send(item,null,true)));
            menu.append(document.createElement("hr"),
                choice("copy","Sao chép liên kết",async () => {
                    try { await navigator.clipboard.writeText(location.href); notify("Đã sao chép liên kết."); }
                    catch { notify("Không thể sao chép. Hãy kiểm tra quyền truy cập bộ nhớ tạm."); }
                }),
                choice("settings","Cài đặt",() => chrome.runtime.sendMessage({type:"settings"})));
            menu.showPopover();
            const r = el.getBoundingClientRect();
            menu.style.left = Math.max(8,Math.min(r.left,innerWidth-menu.offsetWidth-10))+"px";
            menu.style.top = Math.max(8,r.bottom+menu.offsetHeight+12 < innerHeight ?
                r.bottom+6 : r.top-menu.offsetHeight-6)+"px";
            menu.querySelector("button").focus({preventScroll:true});
        }, shorts ? "Tải" : "");
        more.className = "more";
        more.setAttribute("aria-expanded","false");
        menu.addEventListener("toggle",() => more.setAttribute("aria-expanded",String(menu.matches(":popover-open"))));
        el.shadowRoot.append(main,more,menu);
        return el;
    }

    const visible = (selector, scope = document) =>
        Array.from(scope.querySelectorAll(selector)).find(el => el.getClientRects().length && !el.closest("[hidden]"));
    function container(kind) {
        if (kind === "shorts") {
            const bars = document.querySelectorAll("ytd-shorts reel-action-bar-view-model, ytd-reel-video-renderer #actions, ytd-reel-video-renderer #actions-container");
            return Array.from(bars).find(el => {
                const r = el.getBoundingClientRect();
                const middle = r.top + r.height / 2;
                return r.width && r.height && middle > 0 && middle < innerHeight && !el.closest("[hidden]");
            });
        }
        if (kind === "playlist") {
            const header = visible("ytd-playlist-header-renderer, ytd-browse[page-subtype=playlist] yt-page-header-view-model");
            return header && (visible("#buttons, #playlist-actions, .metadata-action-bar, #byline-container",header)?.parentElement || header);
        }
        const active = visible("ytd-watch-metadata") || visible("ytd-watch-flexy #info-contents");
        const scope = active || visible("ytd-watch-flexy, ytd-watch-grid") || document;
        return visible("#top-level-buttons-computed",scope) || visible("#actions-inner",scope)
            || visible("#top-row #actions",scope);
    }

    let bar, frame, route, thumb;
    function sync() {
        frame = 0;
        if (document.hidden) return;
        const item = YTDL.media(location.href);
        const kind = !item ? "" : !item.video ? "playlist" :
            location.pathname.startsWith("/shorts/") ? "shorts" : "video";
        if (route !== location.href || !kind) {
            bar?.remove();
            bar = null;
            route = location.href;
        }
        if (!kind) return;
        const target = container(kind);
        if (!target) { bar?.remove(); return; }
        if (!bar) bar = controls(kind);
        if (bar.parentElement !== target) {
            if (kind === "playlist") target.append(bar);
            else target.prepend(bar);
        }
    }
    function schedule() {
        if (!frame && !document.hidden) frame = requestAnimationFrame(sync);
    }
    const observer = new MutationObserver(records => {
        if (frame) return;
        if (route !== location.href || !bar?.isConnected) return schedule();
        // Ignore unrelated mutations in comments, the player and recommendations.
        for (const change of records) {
            if (change.type === "attributes") {
                if (change.target.contains(bar) || change.target.matches("ytd-watch-flexy,ytd-watch-grid,ytd-watch-metadata,ytd-browse,ytd-reel-video-renderer")) return schedule();
            } else {
                for (const node of change.addedNodes) {
                    if (node.nodeType === 1 && node.matches("ytd-watch-metadata,#top-level-buttons-computed,#actions-inner,reel-action-bar-view-model")) return schedule();
                }
            }
        }
    });
    function navigate() {
        observer.disconnect();
        hideThumb();
        if (document.hidden) return;
        if (YTDL.media(location.href)) {
            const shorts = location.pathname.startsWith("/shorts/");
            observer.observe(document.body, {childList:true,subtree:true,attributes:true,
                attributeFilter: shorts ? ["is-active","hidden"] : ["hidden"]});
        }
        schedule();
    }
    // One delegated hover listener for dynamic feeds, no per-thumbnail observers.
    let hovered;
    function hideThumb() {
        thumb?.remove();
        thumb = hovered = null;
    }
    function thumbPosition(link, rect) {
        // YouTube's sticky topic bar can cover part of the thumbnail even
        // when the link's bounding box is entirely within the viewport.
        const size = 34, inset = 7;
        const x = Math.max(0, rect.left) + inset;
        if (x + size + inset > Math.min(rect.right, innerWidth)) return null;
        const top = Math.max(0, rect.top) + inset;
        const bottom = Math.min(innerHeight, rect.bottom) - inset - size;
        if (bottom < top) return null;
        function exposed(px, py) {
            const hit = document.elementFromPoint(px, py);
            if (!hit) return false;
            if (link.contains(hit)) return true;
            // The autoplay preview is a separate overlay above the original link.
            return !!hit.closest("#video-preview") && document.elementsFromPoint(px, py).includes(link);
        }
        for (const y of [top, bottom]) {
            if (exposed(x, y) && exposed(x + size, y) &&
                exposed(x, y + size) && exposed(x + size, y + size)) return { x, y };
        }
        return null;
    }
    function thumbnail(e) {
        if (document.hidden || !["/","/results"].includes(location.pathname)) return;
        if (e.target === thumb) return;
        if (hovered?.isConnected && (hovered.contains(e.target) || e.target.closest("#video-preview"))) {
            const r = hovered.getBoundingClientRect();
            if (e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom) return;
        }
        hideThumb();
        const selector = 'a#thumbnail, a.yt-lockup-view-model__content-image, a[href*="/shorts/"], a:has(> yt-thumbnail-view-model)';
        const a = e.target.closest(selector) || (e.target.closest("#video-preview") &&
            document.elementsFromPoint(e.clientX,e.clientY).find(n => n.matches(selector)));
        if (!a || !YTDL.media(a.href)) return;
        const rect = a.getBoundingClientRect();
        if (rect.width < 75 || rect.height < 54) return;
        const position = thumbPosition(a, rect);
        if (!position) return;
        hovered = a;
        thumb = host("thumb");
        thumb.id = "ytdl-hover";
        thumb.style.left = position.x + "px";
        thumb.style.top = position.y + "px";
        thumb.shadowRoot.append(button("download","Tải video này",() => send(YTDL.media(a.href)), ""));
        document.body.append(thumb);
    }
    document.addEventListener("scroll",hideThumb,true);
    document.addEventListener("pointerout", e => { if (!e.relatedTarget) hideThumb(); });
    window.addEventListener("resize",hideThumb);
    document.addEventListener("pointerover",thumbnail,true);
    for (const event of ["yt-navigate-finish","yt-page-data-updated","visibilitychange","yt-navigate-start"])
        document.addEventListener(event,navigate);
    for (const event of ["popstate","pageshow"]) window.addEventListener(event,navigate);
    window.addEventListener("resize",schedule);
    document.addEventListener("scrollend", () => {
        if (location.pathname.startsWith("/shorts/")) schedule();
    }, true);
    chrome.runtime.onMessage.addListener((msg, sender, reply) => {
        if (sender.id !== chrome.runtime.id) return;
        if (msg.type === "link") {
            send(YTDL.media(msg.href));
            reply(true);
        } else if (msg.type === "info") {
            const item = YTDL.media(location.href);
            const text = selector => visible(selector)?.textContent?.trim();
            reply(item && {
                ...item,
                title: text("ytd-watch-metadata h1, ytd-playlist-header-renderer h1")
                    || document.title.replace(/ - YouTube$/, ""),
                channel: text("ytd-watch-metadata #channel-name a, ytd-playlist-header-renderer #owner-text, ytd-reel-video-renderer[is-active] #channel-name, yt-reel-channel-bar-view-model a"),
                duration: text(".ytp-time-duration")
            });
        }
    });
    navigate();
})();

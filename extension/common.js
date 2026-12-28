"use strict";
const YTDL = (() => {
    // Only remember quality and quick mode. Ignore legacy stored MP3 preferences.
    const defaults = { height: "best", quick: false };
    const heights = ["best", "2160", "1440", "1080", "720", "480", "360"];
    const settings = () => chrome.storage.local.get(defaults);

    function media(href) {
        let url;
        try { url = new URL(href, "https://www.youtube.com"); } catch { return null; }
        if (!/^https?:$/.test(url.protocol) || url.port || url.username || url.password) return null;
        const path = url.pathname;
        const short = /^(www\.)?youtu\.be$/.test(url.hostname);
        if (!short && !/(^|\.)youtube\.com$/.test(url.hostname)) return null;
        const id = short ? path.slice(1) : path === "/watch" ?
            url.searchParams.get("v") : path.match(/^\/(?:shorts|live)\/([^/]+)/)?.[1];
        const list = url.searchParams.get("list");
        const video = /^[\w-]{11}$/.test(id || "") ? id : "";
        const playlist = (video || path === "/playlist") && /^[\w-]{1,128}$/.test(list || "") ? list : "";
        return video || playlist ? { video, playlist } : null;
    }

    function uri(item, opts, list = false) {
        if (!item) return "ytdl://open/";
        const target = list || !item.video ? { list: item.playlist } : { video: item.video };
        const params = new URLSearchParams(target);
        // A Mix is resolved on the watch page, not the standalone playlist page.
        if (target.list?.startsWith("RD") && item.video) params.set("seed", item.video);
        params.set("format", opts.format === "mp3" ? "mp3" : "mp4");
        if (opts.height !== "best" && heights.includes(opts.height)) params.set("height", opts.height);
        if (target.video && opts.quick && YTDL_PAIR) params.set("quick", YTDL_PAIR);
        return "ytdl://send/?" + params;
    }

    let last = "", time = 0;
    function launch(item, opts, list) {
        const link = uri(item, opts, list);
        if (last === link && Date.now() - time < 1800) return false;
        last = link;
        time = Date.now();
        // Keep the protocol URL out of the page DOM.
        const a = document.createElement("a");
        a.href = link;
        a.click();
        return true;
    }
    const help = "Nếu ứng dụng không mở, vào Cài đặt trong ứng dụng và chọn Đăng ký ytdl://.";
    return { media, uri, launch, settings, heights, help };
})();

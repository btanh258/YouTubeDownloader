"use strict";
(async () => {
    chrome.runtime.sendMessage({ type: "ensure-menus" }).catch(() => {});
    const el = id => document.getElementById(id);
    const opts = await YTDL.settings();
    let format = "mp4";
    const params = new URLSearchParams(location.search);
    let item = null;
    if (params.has("link")) {
        item = YTDL.media(params.get("link"));
    } else {
        const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
        if (tab) {
            try { item = await chrome.tabs.sendMessage(tab.id, { type: "info" }); }
            catch { /* Active tab has no YouTube script. */ }
        }
    }
    let playlist = !!item && !item.video;
    if (item) {
        el("info").hidden = false;
        el("choose").hidden = !(item.video && item.playlist);
        el("title").textContent = item.title || (playlist ? "Playlist YouTube" : "Video YouTube");
        el("title").title = el("title").textContent;
        for (const key of ["duration","channel"]) {
            el(key).textContent = item[key] || "";
            el(key).hidden = !item[key];
        }
        if (item.video) {
            const img = el("photo");
            img.onload = () => { el("frame").hidden = false; };
            img.src = "https://i.ytimg.com/vi/" + item.video + "/mqdefault.jpg";
        }
        el("send").disabled = false;
    } else {
        el("empty").hidden = false;
        el("send").hidden = true;
    }
    el("quick").disabled = !YTDL_PAIR;
    el("help").textContent = YTDL_PAIR ? YTDL.help :
        "Để dùng tải ngay, nạp tiện ích từ thư mục do ứng dụng tạo trong Cài đặt.";
    for (const h of YTDL.heights) {
        el("height").add(new Option(h === "best" ? "Cao nhất" : "Tối đa " + h + "p",h));
    }
    const pressed = (id, on) => el(id).setAttribute("aria-pressed", String(on));
    function render() {
        pressed("single", !playlist);
        pressed("list", playlist);
        pressed("mp4", format === "mp4");
        pressed("mp3", format === "mp3");
        el("quality").hidden = format === "mp3";
        el("height").value = opts.height;
        el("quick").checked = opts.quick;
        el("send").querySelector("span").textContent = playlist ? "Xem playlist" :
            opts.quick ? "Tải ngay" : "Mở trong ứng dụng";
    }
    function save(key, value) {
        opts[key] = value;
        chrome.storage.local.set({ [key]: value });
        render();
    }
    function settings(show) {
        el("prefs").hidden = !show;
        el("settings").setAttribute("aria-expanded", String(show));
        if (show) el("prefs").scrollIntoView({block:"nearest"});
    }
    function send(media) {
        if (!YTDL.launch(media, { ...opts, format }, playlist)) return;
        if (media) {
            format = "mp4";
            render();
        }
        el("status").textContent = "Đang mở ứng dụng. " + YTDL.help;
        el("status").hidden = false;
        el("status").scrollIntoView({block:"nearest"});
    }
    for (const choice of ["mp4","mp3"]) {
        el(choice).onclick = () => { format = choice; render(); };
    }
    el("single").onclick = () => { playlist = false; render(); };
    el("list").onclick = () => { playlist = true; render(); };
    el("height").onchange = e => save("height",e.target.value);
    el("quick").onchange = e => save("quick",e.target.checked);
    el("send").onclick = () => send(item);
    el("open").onclick = () => send(null);
    el("settings").onclick = () => settings(el("prefs").hidden);
    render();
    if (params.has("settings")) settings(true);
})();

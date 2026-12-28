const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const manifest = require("../extension/manifest.json");
const scripts = manifest.content_scripts[0];
assert.ok(scripts.matches.includes("*://*.youtube.com/*"));
for (const file of [...scripts.js, manifest.background.service_worker, "popup.js"]) {
    new vm.Script(fs.readFileSync("extension/" + file, "utf8"), {filename:file});
}

const events = {};
const location = new URL("https://www.youtube.com/");
let observer, watching = false, queued, toolbar, reels = [];
let sent = [];
class Element {
    constructor(name) {
        this.name = name;
        this.dataset = {};
        this.children = [];
        this.style = {};
    }
    setAttribute(k,v) { this[k] = v; }
    addEventListener(k,v) { this[k] = v; }
    attachShadow() { return this.shadowRoot = new Element("shadow"); }
    append(...els) { for (const el of els) el.parentElement = this; this.children.push(...els); }
    prepend(el) { el.remove(); el.parentElement = this; this.children.unshift(el); }
    remove() {
        if (!this.parentElement) return;
        this.parentElement.children = this.parentElement.children.filter(e => e !== this);
        this.parentElement = null;
    }
    get isConnected() { return !!this.parentElement?.live; }
    getClientRects() { return this.live && !this.hidden ? [1] : []; }
    closest() { return null; }
    getBoundingClientRect() { return {top:this.top,width:50,height:200}; }
    click() { sent.push(this.href); }
}
const body = new Element("body");
const hidden = Object.assign(new Element(), {live:true, hidden:true});
const listen = (name,fn) => { events[name] = fn; };
const doc = {
    body, hidden:false, addEventListener:listen,
    querySelectorAll(selector) {
        if (selector.startsWith("ytd-shorts ")) return reels;
        return selector === "#top-level-buttons-computed" && toolbar ? [hidden,toolbar] : [];
    },
    createElement:n => new Element(n),
    createElementNS:(_,n) => new Element(n)
};
const context = vm.createContext({
    URL, URLSearchParams, location, document:doc, window:{addEventListener:listen}, innerHeight:850, innerWidth:960,
    MutationObserver:class {
        constructor(cb) { observer = cb; }
        observe() { watching = true; }
        disconnect() { watching = false; }
    },
    requestAnimationFrame:cb => { queued = cb; return 1; },
    setTimeout() {}, clearTimeout() {},
    chrome:{
        storage:{local:{get:async d=>({...d,format:"mp3",height:"720"})},onChanged:{addListener(){}}},
        runtime:{id:"test",onMessage:{addListener(){}}}
    }
});
function frame() { const fn = queued; queued = null; fn?.(); }
function navigate(path) {
    location.href = new URL(path,location).href;
    events["yt-navigate-finish"]();
    frame();
}
vm.runInContext('const YTDL_PAIR = "test-pair"',context);
for (const name of ["common.js","content.js"]) vm.runInContext(fs.readFileSync("extension/"+name,"utf8"),context);
const api = vm.runInContext("YTDL",context);
const watch = "/watch?v=jNQXAC9IVRw&list=PL_01&index=2";
const item = api.media(watch);
const opts = {format:"mp3",height:"720",quick:true};
assert.equal(api.uri(item,opts),"ytdl://send/?video=jNQXAC9IVRw&format=mp3&height=720&quick=test-pair");
assert.equal(api.uri(item,opts,true),"ytdl://send/?list=PL_01&format=mp3&height=720");
assert.equal(api.uri(api.media("/playlist?list=PL_01"),opts),"ytdl://send/?list=PL_01&format=mp3&height=720");
const mix = api.media("/watch?v=jNQXAC9IVRw&list=RDCpnlt4psFbg");
assert.equal(api.uri(mix,opts,true),"ytdl://send/?list=RDCpnlt4psFbg&seed=jNQXAC9IVRw&format=mp3&height=720");
assert.equal(api.uri(mix,opts),"ytdl://send/?video=jNQXAC9IVRw&format=mp3&height=720&quick=test-pair");
assert.equal(api.uri(api.media("/playlist?list=RDCpnlt4psFbg"),opts),"ytdl://send/?list=RDCpnlt4psFbg&format=mp3&height=720");
assert.equal(api.uri(item,{}),"ytdl://send/?video=jNQXAC9IVRw&format=mp4");
for (const link of ["https://youtu.be/jNQXAC9IVRw","/live/jNQXAC9IVRw","/shorts/jNQXAC9IVRw"])
    assert.equal(api.media(link).video,"jNQXAC9IVRw");
for (const link of ["https://notyoutube.com"+watch,"https://youtube.com.invalid"+watch,"/watch?v=bad","javascript:alert(1)"])
    assert.equal(api.media(link),null);
assert.ok(api.launch(item,opts));
assert.equal(api.launch(item,opts),false);
assert.equal(sent.length,1);

// Home -> watch before YouTube has created the toolbar, then replace it in-place.
frame();
assert.equal(watching,false);
// A scrolled thumbnail may start behind the sticky topic bar. Never cover it.
const card = Object.assign(new Element("a"), {
    href:location.origin + watch, isCard:true, live:true,
    closest:selector => selector.includes("a#thumbnail") ? card : null,
    contains:el => el === card
});
const topics = new Element("nav");
doc.elementFromPoint = (_,y) => y < 73 ? topics : card;
function hoverCard(top) {
    events.scroll();
    card.getBoundingClientRect = () => ({top, bottom:top+295, left:8, right:533, width:525, height:295});
    events.pointerover({target:card, clientX:180, clientY:Math.max(76,top+120)});
    return body.children.find(el => el.id === "ytdl-hover");
}
assert.equal(hoverCard(150).style.top,"157px");
assert.equal(hoverCard(-3).style.top,"251px");
assert.equal(hoverCard(-200),undefined);
assert.equal(hoverCard(830),undefined);
navigate(watch);
assert.equal(watching,true);
toolbar = Object.assign(new Element(),{live:true});
observer([{addedNodes:[]}]);
frame();
const first = toolbar.children[0];
assert.equal(first.id,"btn-yt-dl-custom");
assert.equal(hidden.children.length,0);
navigate(watch);
assert.deepEqual(toolbar.children,[first]);
toolbar.live = false;
toolbar = Object.assign(new Element(),{live:true});
observer([{addedNodes:[]}]);
frame();
assert.deepEqual(toolbar.children,[first]);
doc.hidden = true;
events.visibilitychange();
assert.equal(watching,false);
doc.hidden = false;
events.visibilitychange();
frame();
assert.equal(watching,true);
reels = [Object.assign(new Element(),{top:-510}),Object.assign(new Element(),{top:120})];
navigate("/shorts/jNQXAC9IVRw");
assert.equal(toolbar.children.length,0);
assert.equal(reels[1].children.length,1);
reels[1].top = 1200;
reels[0].top = 100;
events.scrollend();
frame();
assert.equal(reels[0].children.length,1);
assert.equal(reels[1].children.length,0);
navigate("/");
assert.equal(reels[0].children.length,0);
assert.equal(watching,false);
// Even a legacy profile returning format=mp3 must not change the main button.
// Simulate a popup, explicit MP3, and a second send without closing the popup.
async function formatDefaults() {
    await Promise.resolve();
    navigate(watch);
    const main = toolbar.children[0].shadowRoot.children.find(el => el.className === "main");
    main.click({isTrusted:true,preventDefault(){},stopPropagation(){}});
    assert.equal(sent.at(-1),"ytdl://send/?video=jNQXAC9IVRw&format=mp4&height=720");

    const elements = {};
    const get = name => elements[name] ??= {
        setAttribute(k,v){this[k]=v;}, add(){}, querySelector(){return {};}, scrollIntoView(){}
    };
    const writes = [];
    const popup = vm.createContext({
        URL, URLSearchParams, location:{search:"?link="+encodeURIComponent(watch)},
        Option:class {}, document:{getElementById:get,createElement:doc.createElement},
        chrome:{runtime:{sendMessage:async () => {}},storage:{local:{
            get:async defaults => {
                assert.ok(!("format" in defaults));
                return {...defaults, height:"720",quick:true};
            },
            set:v=>writes.push(v)
        }}}
    });
    vm.runInContext('const YTDL_PAIR = "test-pair"',popup);
    for (const file of ["common.js","popup.js"]) {
        await vm.runInContext(fs.readFileSync("extension/"+file,"utf8"),popup);
    }
    assert.equal(get("mp4")["aria-pressed"],"true");
    get("mp3").onclick();
    assert.equal(get("mp3")["aria-pressed"],"true");
    get("send").onclick();
    assert.equal(sent.at(-1),"ytdl://send/?video=jNQXAC9IVRw&format=mp3&height=720&quick=test-pair");
    assert.equal(get("mp4")["aria-pressed"],"true");
    get("send").onclick();
    assert.equal(sent.at(-1),"ytdl://send/?video=jNQXAC9IVRw&format=mp4&height=720&quick=test-pair");
    assert.equal(writes.length,0);
    get("height").onchange({target:{value:"360"}});
    assert.equal(writes[0].height,"360");
}
async function contextMenus() {
    const hooks = {};
    const listen = name => ({ addListener(fn) { hooks[name] = fn; } });
    const menus = new Map();
    const messages = [];
    const windows = [];
    let created = 0;
    const worker = vm.createContext({
        URL, URLSearchParams, console,
        chrome: {
            runtime: {
                id:"test", getURL: path => "chrome-extension://test/" + path,
                onInstalled:listen("install"), onStartup:listen("startup"), onMessage:listen("message")
            },
            contextMenus: {
                onClicked:listen("click"),
                async update(id, options) {
                    if (!menus.has(id)) throw new Error("Missing menu item");
                    menus.set(id, options);
                },
                create(options, done) {
                    created++;
                    menus.set(options.id, options);
                    done();
                }
            },
            tabs: { async sendMessage(id, message) {
                if (id === 0) throw new Error("No content script");
                messages.push(message.href);
                return true;
            } },
            windows: { async create(options) { windows.push(options.url); } }
        }
    });
    worker.importScripts = file => vm.runInContext(fs.readFileSync("extension/" + file,"utf8"),worker);
    worker.importScripts(manifest.background.service_worker);
    await Promise.all([hooks.install(),hooks.startup()]);
    assert.equal(created,2);
    assert.ok(menus.get("send-link").contexts.includes("link"));
    assert.ok(menus.get("send-page").contexts.includes("page"));
    menus.delete("send-link");
    await hooks.startup();
    assert.equal(created,3);
    menus.clear();
    await hooks.message({type:"ensure-menus"},{id:"test"});
    assert.equal(menus.size,2);
    const linkUrl="https://www.youtube.com/watch?v=UKk1Hk5QPhQ";
    const pageUrl="https://www.youtube.com/watch?v=jNQXAC9IVRw";
    await hooks.click({menuItemId:"send-link",linkUrl,pageUrl},{id:1});
    await hooks.click({menuItemId:"send-page",pageUrl},{id:1});
    await hooks.click({menuItemId:"send-link",linkUrl:"https://www.youtube.com/@user",pageUrl},{id:1});
    assert.deepEqual(messages,[linkUrl,pageUrl]);
    await hooks.click({menuItemId:"send-link",linkUrl},{id:0});
    assert.equal(new URL(windows[0]).searchParams.get("link"),linkUrl);
}
Promise.all([formatDefaults(),contextMenus()]).then(() => console.log("Extension navigation, Mix, MP4 defaults, one-off MP3 and context menus OK"))
    .catch(err => { console.error(err); process.exitCode=1; });

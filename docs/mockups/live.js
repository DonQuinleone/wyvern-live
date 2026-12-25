const q = new URLSearchParams(location.search);
const screen = q.get("screen") || "audio", theme = q.get("theme") || "dark", text = +(q.get("text") || 100);
document.documentElement.dataset.theme = theme;
document.documentElement.style.fontSize = 14 * text / 100 + "px";
const show = screen === "show", large = text > 140;
const I = {
  audio: '<path d="M4 9v6h4l5 4V5L8 9H4z"/><path d="M16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12"/>',
  fade: '<path d="M3 5c9 0 9 14 18 14"/><path d="M3 19h18" opacity=".45"/>',
  video: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M10 9l5 3-5 3z"/>',
  group: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  stop: '<rect x="6" y="6" width="12" height="12" rx="1.5"/>', midi: '<path d="M7 4v10M12 4v10M17 4v10M4 4h16v16H4z"/>',
  devamp: '<path d="M4 12a7 7 0 0 1 12-5l2 2M18 4v5h-5M12 19h8m-3-3 3 3-3 3"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>', gear: '<circle cx="12" cy="12" r="3"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>',
  help: '<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 3.6 2.2c-.8.4-1.1.9-1.1 1.8M12 17h.01"/>', plus: '<path d="M12 5v14M5 12h14"/>',
  pause: '<path d="M8 5v14M16 5v14"/>', warn: '<path d="M12 3.5 2.5 20h19z"/><path d="M12 10v4M12 17h.01"/>', check: '<path d="m5 12 5 5 9-10"/>',
  play: '<path d="M7 4.5v15l12-7.5z"/>', arrow: '<path d="M5 12h14m-5-5 5 5-5 5"/>', down: '<path d="m6 9 6 6 6-6"/>', right: '<path d="m9 6 6 6-6 6"/>', lock: '<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>', loop: '<path d="M4 11a6 6 0 0 1 6-6h9m-3-3 3 3-3 3M20 13a6 6 0 0 1-6 6H5m3 3-3-3 3-3"/>'
};
const ic = n => `<svg viewBox="0 0 24 24" aria-hidden="true">${I[n]}</svg>`;
const ib = (n, label) => `<button class="ib" aria-label="${label}" title="${label}">${ic(n)}</button>`;
const m = s => `<span class="mono">${s}</span>`;
// number, type, name, what it does, how it starts, length, bracket, state
const cues = [
  ["1", "group", "Preshow music", "4 tracks, looping", "GO", "18:42", "", "", "Playlist"],
  ["2", "fade", "Preshow out", "Preshow music to −∞ over 6 s, then stop", "GO", "0:06.0", "a"],
  ["3", "video", "Title card", "title-card.png on Projector", `With 2 ${m("+4.0")}`, "∞", "z"],
  ["4", "audio", "Wind bed", "wind-bed.wav", "GO", "∞", "a", "run"],
  ["5", "audio", "Ship's timbers", "timbers.wav", `With 4 ${m("+2.0")}`, "2:10.4", "z", "run"],
  ["6", "audio", "Storm builds", "storm-builds.wav", "GO", "1:24.0", "a", "next"],
  ["7", "fade", "Wind under dialogue", "Wind bed to −18 dB over 4 s", `With 6 ${m("+1.5")}`, "0:04.0", "m", "nx"],
  ["8", "audio", "Mast breaks", "mast-breaks.wav", "After 7", "0:07.2", "z", "nx"],
  ["9", "devamp", "Leave the vamp", "Storm builds, at the end of the loop", "GO", ""],
  ["10", "group", "Shipwreck", "5 cues", "GO", "0:32.5", "", "", "Timeline"],
  ["11", "audio", "Hull groan", "File missing: hull-groan.wav", "GO", "", "", "bad"],
  ["12", "audio", "Island theme", "island-theme.wav", "GO", "3:05.1"],
  ["13", "midi", "Desk scene 14", "Programme 14 to Desk", `With 12`, "", "z"],
  ["14", "stop", "Clear the stage", "Stop everything over 3 s", "GO", "0:03.0"],
];
const selected = { audio: "6", fade: "7", group: "10", show: "" }[screen];
cues[11][6] = "a";
if (screen === "group") cues.splice(10, 4,
  ["10.1", "audio", "Thunder", "thunder.wav", "With 10", "0:20.1", "", "kid"],
  ["10.2", "audio", "Rain", "rain.wav", `With 10 ${m("+3.0")}`, "0:29.5", "", "kid"],
  ["10.3", "audio", "Shouts", "shouts.wav", `With 10 ${m("+7.0")}`, "0:08.4", "", "kid"],
  ["10.4", "audio", "Timber crash", "timber-crash.wav", `With 10 ${m("+15.5")}`, "0:09.8", "", "kid"],
  ["10.5", "fade", "Rain out", "Rain to −∞ over 7 s, then stop", `With 10 ${m("+25.5")}`, "0:07.0", "", "kid"]);
const prog = { 4: "", 5: "41%" };
const row = c => {
  const [n, t, name, does, st, len, br, s, mode] = c;
  const cls = ["cue", s === "run" && "run", s === "next" && "next", n === selected && "sel", s === "kid" && "kid"].filter(Boolean).join(" ");
  const length = s === "run" ? (n === "5" ? "−1:16.9" : "∞") : len;
  return `<div class="${cls}" role="row">${s === "next" ? `<svg class="ph" viewBox="0 0 24 24"><path d="M5 3v18l16-9z"/></svg>` : ""}<div class="br ${br || ""}"></div><div class="no">${n}</div><div class="icon">${ic(t)}</div><div class="nm">${mode ? ic(screen === "group" && n === "10" ? "down" : "right").replace("<svg", '<svg class="tw"') : ""}${name}${mode ? `<span class="mode">${mode}</span>` : ""}</div><div class="does ${s === "bad" ? "bad" : ""}">${does}</div><div class="st">${st}</div><div class="len">${length}</div>${prog[n] ? `<div class="bar" style="width:${prog[n]}"></div>` : ""}</div>`;
};
const f = (l, v) => `<div class="f"><label>${l}</label>${v}</div>`;
const pick = v => `<div class="in pick">${v}</div>`;
const val = (v, u = "") => `<div class="in">${m(v)}${u ? `<span class="u">${u}</span>` : ""}</div>`;
const tog = (l, on) => `<span class="tog ${on ? "on" : ""}" role="switch" aria-checked="${!!on}"><i></i>${l}</span>`;
const wave = () => { let a = "", b = ""; for (let i = 0; i <= 380; i++) { const e = 6 + 34 * (0.25 + 0.75 * i / 380) * (0.45 + 0.55 * Math.abs(Math.sin(i * 0.37) * Math.cos(i * 0.113) + 0.3 * Math.sin(i * 1.9))); a += `${i},${(50 - e).toFixed(1)} `; b = `${i},${(50 + e).toFixed(1)} ` + b; } return `<svg viewBox="0 0 380 100" preserveAspectRatio="none"><polygon points="${a}${b}"/></svg>`; };
const starts = s => `<div class="sec"><h2>Starts</h2>${s}</div>`;
const inspectors = {
  audio: `<header>${ic("audio")}<span class="mono">6</span><b>Storm builds</b><span class="grow"></span>${ib("play", "Preview")}</header>
    ${starts(f("When", `<div class="seg" role="radiogroup"><button aria-checked="true">On GO</button><button>With 5</button><button>After 5</button></div>`) + f("Delay", val("0.0", "s")) + f("Also by", `<div class="pair">${pick("Key F2")}${ib("plus", "Add a trigger")}</div>`))}
    <div class="sec"><h2>Audio</h2><div class="wave">${wave()}<div class="loop" style="left:38%;width:24%"><span>Vamp ∞</span></div></div>
      ${f("File", `<div class="in pick">storm-builds.wav</div>`)}${f("From, to", `<div class="pair">${val("0:00.0")}${val("1:24.0")}</div>`)}</div>
    <div class="sec"><h2>Levels <span class="grow"></span></h2>
      <div class="fader"><span class="muted">Main</span><div class="rail" style="--v:71%"></div><div class="in">−3.0</div></div>
      <table class="mx"><thead><tr><th style="width:5.4rem"></th><th>Main L</th><th>Main R</th><th>Sub</th><th>Rear L</th><th>Rear R</th></tr></thead><tbody>
      <tr><th>Left</th><td class="v">0</td><td></td><td class="v">−6</td><td class="v">−12</td><td></td></tr><tr><th>Right</th><td></td><td class="v">0</td><td class="v">−6</td><td></td><td class="v">−12</td></tr></tbody></table></div>`,
  fade: `<header>${ic("fade")}<span class="mono">7</span><b>Wind under dialogue</b><span class="grow"></span>${ib("play", "Preview")}</header>
    ${starts(f("When", `<div class="seg" role="radiogroup"><button>On GO</button><button aria-checked="true">With 6</button><button>After 6</button></div>`) + f("Delay", val("1.5", "s after 6 starts")))}
    <div class="sec"><h2>Fade</h2>${f("Target", pick(`${m("4")} Wind bed`))}${f("Over", val("4.0", "s"))}
      ${f("Levels", `<div class="seg" role="radiogroup"><button aria-checked="true">Go to</button><button>Change by</button></div>`)}
      <div style="height:.4rem"></div>
      <div class="ft"><span class="chk on">${ic("check")}</span><span>Main</span><span class="mono muted">−4.0</span>${ic("arrow")}<div class="in">−18.0</div></div>
      <div class="ft off"><span class="chk"></span><span>Left to Main L</span><span class="mono">0.0</span></div>
      <div class="ft off"><span class="chk"></span><span>Right to Main R</span><span class="mono">0.0</span></div>
      <div class="ft"><span class="chk on">${ic("check")}</span><span>Left to Rear L</span><span class="mono muted">−∞</span>${ic("arrow")}<div class="in">−10.0</div></div>
      <div class="ft"><span class="chk on">${ic("check")}</span><span>Right to Rear R</span><span class="mono muted">−∞</span>${ic("arrow")}<div class="in">−10.0</div></div>
      ${f("Then", tog("Stop Wind bed", false))}</div>
    <div class="sec"><h2>Curve</h2>${f("Shape", pick("S-curve"))}<div style="height:.3rem"></div><div class="curve"><svg viewBox="0 0 380 90" preserveAspectRatio="none"><path vector-effect="non-scaling-stroke" d="M8 12C190 12 190 78 372 78"/></svg></div></div>`,
  group: `<header>${ic("group")}<span class="mono">10</span><b>Shipwreck</b><span class="grow"></span>${ib("play", "Preview")}</header>
    ${starts(f("When", `<div class="seg" role="radiogroup"><button aria-checked="true">On GO</button><button>With 9</button><button>After 9</button></div>`) + f("Delay", val("0.0", "s")))}
    <div class="sec"><h2>Cues inside</h2>${f("Play", pick("Timeline"))}<div style="height:.5rem"></div>
      <div class="tl"><div class="r"><span style="left:0;width:62%">10.1 Thunder</span></div><div class="r"><span style="left:9%;width:88%">10.2 Rain</span></div><div class="r"><span style="left:22%;width:26%">10.3 Shouts</span></div><div class="r"><span style="left:48%;width:30%">10.4 Timber crash</span></div><div class="r"><span style="left:78%;width:21%">10.5 Rain out</span></div></div></div>
    <div class="sec"><h2>Notes</h2><div class="in" style="min-height:4.4rem;align-items:flex-start;padding-top:.45rem">Wait for the lights to drop.</div></div>`,
};
const running = `<section class="running" aria-label="Running"><h2>Running</h2>
  <div class="rc"><span class="no">4</span><span>Wind bed</span><div class="track"><i style="width:100%;opacity:.45"></i></div><span class="mono" style="text-align:right">0:52.3</span><span class="left-t">∞</span><span class="acts">${ib("pause", "Pause Wind bed")}${ib("stop", "Stop Wind bed")}</span></div>
  <div class="rc"><span class="no">5</span><span>Ship's timbers</span><div class="track"><i style="width:41%"></i></div><span class="mono" style="text-align:right">0:53.5</span><span class="left-t">−1:16.9</span><span class="acts">${ib("pause", "Pause Ship's timbers")}${ib("stop", "Stop Ship's timbers")}</span></div></section>`;
const side = `<aside class="side" aria-label="Running"><h2>Running</h2>
  <div class="big"><b>Wind bed</b><span class="mono t">∞</span><span class="acts">${ib("pause", "Pause")}${ib("stop", "Stop")}</span><div class="track"><i style="width:100%;opacity:.45"></i></div></div>
  <div class="big"><b>Ship's timbers</b><span class="mono t">−1:16.9</span><span class="acts">${ib("pause", "Pause")}${ib("stop", "Stop")}</span><div class="track"><i style="width:41%"></i></div></div>
  <h2>Outputs</h2><div class="outs"><div><span>Main</span><div class="track"><i style="width:66%"></i></div>${m("−14")}</div><div><span>Sub</span><div class="track"><i style="width:44%"></i></div>${m("−26")}</div><div><span>Rear</span><div class="track"><i style="width:22%"></i></div>${m("−41")}</div></div></aside>`;
document.body.innerHTML = `<div class="win ${show ? "show" : ""} ${large ? "large" : ""}">
  <div class="top"><div class="lights"><i></i><i></i><i></i></div><span class="show-name">The Tempest</span>
    <div class="seg"><button aria-pressed="${!show}">Edit</button><button aria-pressed="${show}">Show</button></div><span class="grow"></span>
    ${show ? `<span class="mono" style="font-size:1.5rem;font-weight:500">19:42:08</span><span class="grow"></span>` : `<button class="btn">Add cue</button>`}
    <span class="state warn" title="1 problem">${ic("warn")}${m("1")}</span><span class="state"><i></i><span class="dev">Scarlett 18i20</span></span>${show ? "" : ib("search", "Find")}${ib("gear", "Settings")}</div>
  <div class="stage"><button class="go">GO</button><div class="next"><h1>${m("6")}Storm builds</h1>${show ? `<p>After the Boatswain: “What cares these roarers for the name of king?”</p>` : ""}
    <ul class="starts"><li>${m("+1.5")}Wind under dialogue</li><li>${m("+5.5")}Mast breaks</li></ul></div>
    <div class="trans"><button class="btn">Pause all</button><button class="btn stop">Stop all</button></div></div>
  <div class="body"><div class="left"><div class="tabs" role="tablist"><button role="tab" aria-selected="true">Act 1</button><button role="tab">Act 2</button><button role="tab">Spot effects</button>${show ? "" : ib("plus", "Add a cue list")}</div>
    <div class="list" role="grid"><div class="cols"><span></span><span style="text-align:right">No.</span><span></span><span>Name</span>${show ? "" : "<span>Does</span>"}<span>Starts</span><span style="text-align:right">Length</span></div>${cues.map(row).join("")}</div>
    ${show ? "" : running}</div>${show ? side : `<aside class="insp" aria-label="Inspector">${inspectors[screen]}</aside>`}</div></div>`;

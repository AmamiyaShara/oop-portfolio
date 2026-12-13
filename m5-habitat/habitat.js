window.POWER_PLANT_MODE = "habitat";
window.POWER_PLANT_WASM = "../m3-creature/pkg/residual_city.wasm?v=36";

(() => {
  let capture = null;
  let detector = null;
  let lastHand = 0;
  let manualUntil = 0;
  let current = "natural";
  const $ = id => document.getElementById(id);
  const label = { natural: "自然循環", gust: "陣風增強，種子飄散", shade: "遮蔭，花朵枯萎" };
  const connections = [[0,1],[1,2],[2,3],[3,4],[0,5],[5,6],[6,7],[7,8],
    [5,9],[9,10],[10,11],[11,12],[9,13],[13,14],[14,15],[15,16],
    [13,17],[17,18],[18,19],[19,20],[0,17]];

  function applyGesture(mode) {
    if (mode === current) return;
    current = mode;
    $("gesture-label").textContent = label[mode];
    if (mode === "natural") {
      $("auto-toggle").checked = true;
      $("auto-sun-toggle").checked = true;
    } else if (mode === "gust") {
      $("auto-toggle").checked = false;
      $("wind-slider").value = 95;
      $("auto-sun-toggle").checked = true;
    } else {
      $("auto-toggle").checked = true;
      $("auto-sun-toggle").checked = false;
      $("sunlight-slider").value = 4;
    }
  }

  function drawSkeleton(points) {
    const canvas = $("skeleton-overlay"), ctx = canvas.getContext("2d");
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    if (!points || points.length < 21) return;
    ctx.strokeStyle = "#d5eab6";
    ctx.fillStyle = "#eac987";
    ctx.lineWidth = 2;
    for (const [a,b] of connections) {
      ctx.beginPath(); ctx.moveTo(points[a].x, points[a].y);
      ctx.lineTo(points[b].x, points[b].y); ctx.stroke();
    }
    for (const p of points) {
      ctx.beginPath(); ctx.arc(p.x, p.y, 3, 0, Math.PI * 2); ctx.fill();
    }
  }

  function gotHands(hands) {
    if (!capture) return;
    const hand = hands?.[0];
    if (!hand?.keypoints || hand.keypoints.length < 21) return;
    lastHand = performance.now();
    drawSkeleton(hand.keypoints);
    if (lastHand < manualUntil) return;
    const p = hand.keypoints;
    const dist = (a,b) => Math.hypot(p[a].x - p[b].x, p[a].y - p[b].y);
    const pinch = dist(4,8) / Math.max(1, dist(0,9));
    applyGesture(pinch < 0.34 ? "shade" : "gust");
  }

  function loadMl5() {
    if (window.ml5) return Promise.resolve();
    return new Promise((resolve, reject) => {
      const script = document.createElement("script");
      script.src = "https://unpkg.com/ml5@1.4.0/dist/ml5.min.js";
      script.onload = resolve;
      script.onerror = () => reject(new Error("ml5 載入失敗，請檢查網路"));
      document.head.append(script);
    });
  }

  async function startCamera() {
    $("camera-start").disabled = true;
    $("camera-status").textContent = "正在開啟鏡頭與載入手勢模型…";
    try {
      if (!navigator.mediaDevices?.getUserMedia) throw new Error("鏡頭需使用 HTTPS 或 localhost 開啟");
      await loadMl5();
      capture = createCapture(VIDEO);
      capture.size(320, 240);
      capture.parent("camera-preview");
      capture.elt.style.width = "100%";
      capture.elt.style.height = "100%";
      capture.elt.setAttribute("playsinline", "");
      await new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error("鏡頭沒有回應；請檢查權限")), 12000);
        capture.elt.addEventListener("loadeddata", () => { clearTimeout(timer); resolve(); }, { once: true });
        capture.elt.addEventListener("error", () => { clearTimeout(timer); reject(new Error("鏡頭啟動失敗")); }, { once: true });
        if (capture.elt.readyState >= 2) { clearTimeout(timer); resolve(); }
      });
      detector = await new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error("手勢模型載入逾時，請檢查網路")), 20000);
        const model = ml5.handPose({}, ready => {
          clearTimeout(timer);
          resolve(ready || model);
        });
      });
      detector.detectStart(capture, gotHands);
      $("camera-stop").disabled = false;
      $("camera-status").textContent = "鏡頭已開啟。請把手放進畫面。";
    } catch (error) {
      stopCamera();
      $("camera-status").textContent = `無法使用鏡頭：${error.message}。仍可用模擬按鈕試玩。`;
    }
  }

  function stopCamera() {
    detector?.detectStop?.();
    detector = null;
    if (capture) {
      capture.elt.srcObject?.getTracks().forEach(track => track.stop());
      capture.remove(); capture = null;
    }
    $("skeleton-overlay").getContext("2d").clearRect(0,0,320,240);
    $("camera-start").disabled = false;
    $("camera-stop").disabled = true;
    applyGesture("natural");
  }

  function manual(mode) {
    manualUntil = performance.now() + 4000;
    applyGesture(mode);
    $("camera-status").textContent = mode === "gust" ? "模擬陣風，持續四秒" : "模擬遮光，持續四秒";
  }

  document.addEventListener("DOMContentLoaded", () => {
    $("camera-start").addEventListener("click", startCamera);
    $("camera-stop").addEventListener("click", () => { stopCamera(); $("camera-status").textContent = "鏡頭已關閉。"; });
    $("manual-wind").addEventListener("click", () => manual("gust"));
    $("manual-shade").addEventListener("click", () => manual("shade"));
    setInterval(() => {
      const now = performance.now();
      if (now < manualUntil) return;
      if (now - lastHand > 1100) {
        drawSkeleton(null);
        applyGesture("natural");
      }
    }, 250);
  });
  window.powerPlantOnState = () => {};
})();

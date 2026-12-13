# M5 製作與查證筆記（2026-12-14）

## 課程對照

[課程 M5 里程碑](https://course.interaction.tw/oop/#milestones)要求：族群活在有場景的棲地中、用 ml5 手部或臉部骨架接進觀眾、至少兩條刺激反應、用一句話定義觀眾身分，並在不同光線和距離測試。課程的展場提醒還有載入狀態、隱私告知與滑鼠備援。

## 工具比較

| 做法 | 優點 | 取捨 |
|---|---|---|
| [ml5.js HandPose](https://github.com/ml5js/ml5-next-gen) | 有現成 21 點手骨架，適合捏合與張掌；與既有 p5.js 相容。 | 首次須下載模型，受鏡頭與光線影響。選用固定版本 1.4.0，避免展示當天自動更新。 |
| [ml5.js FaceMesh](https://github.com/ml5js/ml5-next-gen) | 適合靠近、張嘴等臉部互動。 | 本作品的風／遮蔭用手更直觀，也較容易在不露臉的情況參與。 |
| [MediaPipe 手勢辨識](https://github.com/google-ai-edge/mediapipe) | 可直接分類固定手勢。 | 需另一套接法；目前 ml5 的關鍵點已足以計算拇指與食指距離。 |

實作參考 [ml5 HandPose 入門](https://docs.ml5js.org/) 的 `detectStart(video, callback)` 與 [ml5 GitHub 範例索引](https://github.com/ml5js/ml5-next-gen/blob/main/examples/README.md)。[p5 createCapture 參考](https://github.com/processing/p5.js/wiki/Beyond-the-canvas)說明了影片元素；[MDN getUserMedia](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia)說明 HTTPS、localhost 與鏡頭授權。p5 1.x 中，模型就緒需要等 callback；第一次測試發現若太早 `detectStart()`，會出現 `estimateHands` 為 null，因此改成等待模型 callback 後才啟動辨識。

## 場景與互動

棲地沿用 M3 製作的殘破風井；牆體、懸吊排風機、管線、太陽能板、框邊藤蔓和裂縫都由 Rust 程式繪出。沒有另外宣稱使用 WFC 或真正的 space colonization，因為目前的藤蔓路徑是手寫幾何與程序式位置，不是那兩個演算法。

手部骨架以線段與關節點覆蓋在鏡頭預覽上。拇指與食指距離除以手掌尺寸，降低近遠距離造成的判斷差異；小於門檻是捏合遮光，其餘辨識到的手是陣風。手離開一秒後回到自動風與日夜。手動按鈕維持四秒，是鏡頭失效時的備援。鏡頭影像只在頁面本機處理，不寫入檔案，程式也不發送影像。

## 已驗證與待驗證

- Chrome 自動測試：合成鏡頭下 ml5 1.4.0 模型可載入，鏡頭可啟動和關閉，無頁面錯誤。
- Chrome 自動測試：手動陣風讓風力升高、手動遮光讓日照降低，四秒後回到自然循環。
- 展示電腦效能有限，M5 與 M4 共用低裝飾量場景和自動降解析度設定；實際投影機仍需現場量測畫格率。M3 原頁保留較高畫質。
- **尚未用真人手測**：不同光線、鏡頭距離、骨架位置與張掌／捏合辨識。請我在自己的筆電、上課教室與期末展場各試一次，再補截圖或影片。
- 觀眾是誰的敘事目前只是暫定句，需要由我親自確認。反思與設計理由也由我自己寫。

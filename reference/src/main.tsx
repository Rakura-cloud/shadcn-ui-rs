import { createRoot } from "react-dom/client"
import "./index.css"
import { App } from "./App"

const params = new URLSearchParams(location.search)
if (params.get("zoom")) document.documentElement.style.zoom = params.get("zoom")!
if (params.get("theme") === "dark") document.documentElement.classList.add("dark")
// Snapshots of sliding panels must not catch the entrance mid-flight.
if (/^(alert|sheet|drawer|hovercard|dropdown|context|menubar|navmenu|command|combobox|calendar|nativeselect|scrollarea|resizable|carousel|sonner|sidebar|chart)/.test(params.get("scene") ?? "")) {
  const style = document.createElement("style")
  style.textContent = "*,*::before,*::after{animation:none!important;transition:none!important}"
  document.head.append(style)
}
// Radix's navigation menu mounts its content after a measuring pass: hold the load event (and with
// it the headless screenshot) with a slow image from `cargo xtask slow-server`.
if (params.get("scene") === "navmenu") new Image().src = "http://127.0.0.1:8002/slow.png?" + Date.now()
createRoot(document.getElementById("root")!).render(<App scene={params.get("scene")} />)

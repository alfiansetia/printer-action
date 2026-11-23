/* Entry widget melayang (mini.html). Ringan: tanpa sidebar/store penuh. */

import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/components.css";
import "./styles/mini.css";

import { renderMini } from "./views/mini";

// Matikan menu klik kanan (Inspect dkk) di widget melayang.
window.addEventListener("contextmenu", (e) => e.preventDefault());

const mount = document.getElementById("mini");
if (!mount) throw new Error("#mini tidak ditemukan");
renderMini(mount);

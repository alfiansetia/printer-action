/* Entry jendela utama. Impor CSS per-modul (jangan gabung). */

import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/layout.css";
import "./styles/components.css";
import "./styles/views.css";

import { bootShell } from "./app/shell";

const mount = document.getElementById("app");
if (!mount) throw new Error("#app tidak ditemukan");
bootShell(mount);

import { createApp } from "vue";
import App from "./App.vue";
import i18n from "./i18n";
import "remixicon/fonts/remixicon.css";
import "./styles/app.classic.css";
import "./styles/shared.classic.css";
import "./styles/app.glass.css";
import "./styles/shared.glass.css";

createApp(App).use(i18n).mount("#app");

const LATEST_RELEASE = 'https://github.com/KidiXDev/vnexus-rs/releases/latest';

export const SITE_LINKS = {
  github: 'https://github.com/KidiXDev/vnexus-rs',
  setup: import.meta.env.VITE_SETUP_URL ?? LATEST_RELEASE,
  playApk: import.meta.env.VITE_PLAY_APK_URL ?? LATEST_RELEASE,
  license: 'https://github.com/KidiXDev/vnexus-rs/blob/main/LICENSE',
  vndb: 'https://vndb.org',
  lunaTranslator: 'https://github.com/HIllya51/LunaTranslator',
  magpie: 'https://github.com/Blinue/Magpie',
  obsStudio: 'https://github.com/obsproject/obs-studio',
  xenon: 'https://github.com/KidiXDev/xenon',
  localeEmulator: 'https://github.com/xupefei/Locale-Emulator',
  seiyaSaiga: 'https://seiya-saiga.com',
  tauri: 'https://tauri.app',
} as const;

export interface ScreenshotItem {
  id: 'library' | 'detail' | 'character' | 'statistic';
  label: string;
  title: string;
  caption: string;
  src: string;
  alt: string;
}

export const SCREENSHOTS: readonly ScreenshotItem[] = [
  {
    id: 'library',
    label: 'Library',
    title: 'Your visual novel library',
    caption: 'Grid or list, instant search, tags, and favorites. Smooth at thousands of titles.',
    src: '/images/library.webp',
    alt: 'VNexus library view showing a grid of visual novel covers with search, filter, sort, and size controls',
  },
  {
    id: 'detail',
    label: 'Details',
    title: 'VNDB metadata and launch controls',
    caption: 'Covers, tags, and release info from VNDB. Play and walkthroughs are one click away.',
    src: '/images/detail.webp',
    alt: 'VNexus game detail view for D.C.5 Da Capo 5 with a blurred cover backdrop, tags, play button, and overview',
  },
  {
    id: 'character',
    label: 'Characters',
    title: 'Spoiler-safe character browser',
    caption: 'The full cast from VNDB, grouped by role, with spoiler filters.',
    src: '/images/character.webp',
    alt: 'VNexus character browser for D.C.5 showing protagonist Kujou Souma and five main characters, with a No Spoilers toggle',
  },
  {
    id: 'statistic',
    label: 'Statistics',
    title: 'Playtime analytics',
    caption: 'Total hours, streaks, daily activity, and when you read most.',
    src: '/images/statistic.webp',
    alt: 'VNexus statistics dashboard with total playtime, an activity area chart, and a playtime share donut chart',
  },
];

export interface TranslatorSample {
  id: string;
  scene: string;
  sceneJp: string;
  speakerJp: string;
  speakerEn: string;
  original: string;
  glossaryTerms: readonly { jp: string; en: string }[];
  llmTranslation: string;
  googleTranslation: string;
}

export const TRANSLATOR_SAMPLES: readonly TranslatorSample[] = [
  {
    id: 'sakura-island',
    scene: 'Rooftop at dusk',
    sceneJp: '夕暮れの屋上',
    speakerJp: '九条 颯真',
    speakerEn: 'Kujou Souma',
    original: '鏡島の空に一番近いこの場所で、水鏡湖に映る桜並木を眺めていた。',
    glossaryTerms: [
      { jp: '鏡島', en: 'Kagamijima' },
      { jp: '水鏡湖', en: 'Lake Mikagami' },
    ],
    llmTranslation:
      'Here on Kagamijima, in the place closest to the sky, I gazed out at the cherry trees reflected on Lake Mikagami.',
    googleTranslation:
      'In this place closest to the sky of Kagamijima, I was looking at the row of cherry trees reflected in Lake Mikagami.',
  },
  {
    id: 'council-room',
    scene: 'Student council room',
    sceneJp: '生徒会室',
    speakerJp: '時坂 ゆきな',
    speakerEn: 'Tokisaka Yukina',
    original:
      '生徒会長として見過ごせないわ。放課後、鏡学園の中庭まで来てもらえるかしら？',
    glossaryTerms: [
      { jp: '時坂 ゆきな', en: 'Tokisaka Yukina' },
      { jp: '鏡学園', en: 'Kagami Gakuen' },
    ],
    llmTranslation:
      "As student council president, I can't let that slide. Could you meet me in the Kagami Gakuen courtyard after school?",
    googleTranslation:
      'As student council president, I cannot overlook this. Could you come to the courtyard of Kagami Gakuen after school?',
  },
  {
    id: 'midnight-promise',
    scene: 'Starry promenade',
    sceneJp: '星降る遊歩道',
    speakerJp: '八坂 愛乃亜',
    speakerEn: 'Yasaka Menoa',
    original:
      'ねえ颯真、もし明日この魔法が解けてしまっても、今日のことは絶対に忘れないでね。',
    glossaryTerms: [
      { jp: '颯真', en: 'Souma' },
      { jp: '八坂 愛乃亜', en: 'Yasaka Menoa' },
    ],
    llmTranslation:
      "Hey Souma, even if this magic fades tomorrow, promise me you'll never forget today.",
    googleTranslation:
      'Hey Souma, even if this magic wears off tomorrow, never forget what happened today, okay?',
  },
];

export interface ShelfGame {
  title: string;
  developer: string;
  year: number;
  tags: readonly string[];
  hours: number;
}

export const SAMPLE_SHELF: readonly ShelfGame[] = [
  { title: 'D.C.5 ~Da Capo 5~', developer: 'CIRCUS', year: 2023, tags: ['Magic', 'Romance'], hours: 45 },
  { title: 'Amatsutsumi', developer: 'Purple software', year: 2022, tags: ['Fantasy', 'Romance'], hours: 38 },
  { title: 'Senren＊Banka', developer: 'Yuzusoft', year: 2016, tags: ['Comedy', 'Romance'], hours: 52 },
  { title: 'Riddle Joker', developer: 'Yuzusoft', year: 2018, tags: ['Psychic powers', 'Romance'], hours: 41 },
  { title: 'Summer Pockets', developer: 'Key', year: 2018, tags: ['Drama', 'Island'], hours: 64 },
  { title: 'Aokana: Four Rhythms Across the Blue', developer: 'sprite', year: 2014, tags: ['Sports', 'Romance'], hours: 33 },
  { title: 'Fate/stay night', developer: 'TYPE-MOON', year: 2004, tags: ['Action', 'Fantasy'], hours: 47 },
  { title: 'Muv-Luv', developer: 'âge', year: 2003, tags: ['Mecha', 'Drama'], hours: 29 },
];

export const FAQ_ITEMS = [
  {
    question: 'Do I need an account?',
    answer:
      'No. Your library, covers, playtime, and settings stay on your PC. No account, no telemetry. VNexus only goes online for game details, artwork, walkthroughs, downloads, updates, and the translator you pick.',
  },
  {
    question: 'Will uninstalling VNexus delete my games?',
    answer: 'No. VNexus only links to your games. Uninstalling leaves them untouched.',
  },
  {
    question: 'Does it work with my Steam games?',
    answer:
      'Yes. Import from Steam finds your installed visual novels and links them to VNDB. They start through Steam, so its overlay and screenshots still work, and VNexus tracks the playtime.',
  },
  {
    question: 'How do I play on my phone?',
    answer:
      'Install the VNexus Play APK from the same GitHub release on Android 10 or newer. Turn on Remote Play in VNexus settings, then pair the phone with a QR code or PIN. Both need to be on the same local network.',
  },
  {
    question: 'Which translators work?',
    answer:
      'Google Translate out of the box, plus any OpenAI-compatible API: OpenAI, DeepSeek, OpenRouter, Gemini, or a local Ollama model. API keys are encrypted on your PC.',
  },
  {
    question: 'What does Windows need?',
    answer:
      'Windows 10 or 11 (64-bit) with WebView2, which Windows 11 already has. The translator downloads about 66 MB the first time you turn it on.',
  },
  {
    question: 'Can I move my library to another PC?',
    answer: 'Yes. Export everything into one .vnxpkg file and import it on the other PC.',
  },
] as const;

export const ACKNOWLEDGEMENTS = [
  { name: 'LunaTranslator', detail: 'Text hooking for the translator', href: SITE_LINKS.lunaTranslator },
  { name: 'Magpie', detail: 'Window upscaling', href: SITE_LINKS.magpie },
  { name: 'OBS Studio', detail: 'Game capture for screenshots', href: SITE_LINKS.obsStudio },
  { name: 'Xenon', detail: 'Streaming to VNexus Play', href: SITE_LINKS.xenon },
  { name: 'Locale Emulator', detail: 'Japanese locale launching', href: SITE_LINKS.localeEmulator },
  { name: 'VNDB', detail: 'Metadata, screenshots, and characters', href: SITE_LINKS.vndb },
  { name: 'Seiya Saiga', detail: 'Walkthroughs for the guide reader', href: SITE_LINKS.seiyaSaiga },
] as const;

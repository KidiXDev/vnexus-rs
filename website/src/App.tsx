import { useState } from 'react';

import { Board } from './components/board/Board';
import { Footer } from './components/Footer';
import { GetStarted } from './components/GetStarted';
import { HeroSection } from './components/HeroSection';
import { LightboxModal } from './components/LightboxModal';
import { LocalFirst } from './components/LocalFirst';
import { Navbar } from './components/Navbar';
import { PhoneSection } from './components/PhoneSection';
import type { ScreenshotItem } from './data/site-data';

export function App() {
  const [lightbox, setLightbox] = useState<ScreenshotItem | null>(null);

  return (
    <div className="min-h-screen text-foreground">
      <Navbar />
      <main>
        <HeroSection onOpenLightbox={setLightbox} />
        <PhoneSection />
        <Board />
        <LocalFirst />
        <GetStarted />
      </main>
      <Footer />
      <LightboxModal screenshot={lightbox} onClose={() => setLightbox(null)} />
    </div>
  );
}

export default App;

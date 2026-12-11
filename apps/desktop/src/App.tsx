import { useEffect, useRef, useState, type ReactNode } from 'react';
import { DEFAULT_KEYMAP } from '@fl/qte';
import type { GameView } from '@fl/game-contracts';
import { GameProvider, useGame } from './engine/store';
import { useBackHandler, watchBackground } from './engine/lifecycle';
import { I18nProvider, useI18n, type Lang } from './i18n';
import { Announcer, Toasts } from './ui/components';
import { EngineBanner } from './ui/EngineBanner';
import { BusyIndicator } from './ui/BusyIndicator';
import { readableInk } from './ui/color';
import { useFocusOnMount } from './ui/focus';
import { sound } from './audio/sound';
import { Title } from './screens/Title';
import { CreateCareer } from './screens/CreateCareer';
import { Hub } from './screens/Hub';
import { Match } from './screens/Match';
import { ContractPage } from './screens/Contract';
import { LifePage } from './screens/Life';
import { HallOfFamePage, RetiredScreen } from './screens/Legacy';
import { PostMatch, PreMatch, SeasonEnd } from './screens/MatchDay';
import {
  ClubPage,
  JournalPage,
  LeaguePage,
  PlayerPage,
  SavesPage,
  SettingsPage,
  type UiPrefs,
} from './screens/Pages';

type Tab = 'hub' | 'player' | 'club' | 'contract' | 'life' | 'league' | 'journal' | 'saves' | 'settings';
const TABS: Tab[] = ['hub', 'player', 'club', 'contract', 'life', 'league', 'journal', 'saves', 'settings'];

function loadPrefs(): UiPrefs {
  try {
    const raw = localStorage.getItem('fl.prefs');
    if (raw)
      return {
        lang: 'fr',
        reducedMotion: false,
        keymap: DEFAULT_KEYMAP,
        volume: 0.6,
        muted: false,
        textScale: 1,
        highContrast: false,
        ...(JSON.parse(raw) as Partial<UiPrefs>),
      };
  } catch {
    /* storage unavailable: defaults */
  }
  const reduced = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  return {
    lang: 'fr',
    reducedMotion: reduced,
    keymap: DEFAULT_KEYMAP,
    volume: 0.6,
    muted: false,
    textScale: 1,
    highContrast: false,
  };
}

function Shell({
  view,
  prefs,
  setPrefs,
  onExit,
}: {
  view: GameView;
  prefs: UiPrefs;
  setPrefs: (p: UiPrefs) => void;
  onExit: () => void;
}) {
  const { t } = useI18n();
  const [tab, setTab] = useState<Tab>('hub');
  const [reportOpen, setReportOpen] = useState(false);
  const { phase } = view;

  // Android back: leave a page for the hub; never quit in the middle of a match.
  useBackHandler(
    () => {
      if (phase === 'match') return true;
      if (phase === 'post_match' && reportOpen) {
        setReportOpen(false);
        return true;
      }
      if (tab !== 'hub') {
        setTab('hub');
        return true;
      }
      return false;
    },
    true,
    // Re-armed whenever Back has something to do: a tab, a match, the report.
    phase === 'match' || (phase === 'post_match' && reportOpen) || tab !== 'hub',
  );

  useEffect(() => {
    if (phase !== 'post_match') setReportOpen(false);
    if (phase === 'pre_match' || phase === 'match' || phase === 'season_end') setTab('hub');
  }, [phase]);

  useEffect(() => {
    const r = document.documentElement.style;
    r.setProperty('--club', view.club.primary_color);
    r.setProperty('--club-2', view.club.secondary_color);
    r.setProperty('--club-ink', readableInk(view.club.primary_color, view.club.secondary_color));
  }, [view.club.primary_color, view.club.secondary_color]);

  // Full-screen match flow and end of career.
  if (phase === 'retired') return <RetiredScreen view={view} onExit={onExit} />;
  if (phase === 'pre_match') return <PreMatch view={view} />;
  if (phase === 'match' || (phase === 'post_match' && !reportOpen)) {
    return (
      <Match
        view={view}
        onReport={() => setReportOpen(true)}
        reducedMotion={prefs.reducedMotion}
        highContrast={prefs.highContrast}
        keymap={prefs.keymap}
      />
    );
  }
  if (phase === 'post_match' && view.last_report) return <PostMatch view={view} report={view.last_report} />;

  const me = view.protagonist;
  let page;
  switch (tab) {
    case 'player':
      page = <PlayerPage view={view} />;
      break;
    case 'club':
      page = <ClubPage view={view} />;
      break;
    case 'contract':
      page = <ContractPage view={view} />;
      break;
    case 'life':
      page = <LifePage view={view} />;
      break;
    case 'league':
      page = <LeaguePage view={view} />;
      break;
    case 'journal':
      page = <JournalPage view={view} />;
      break;
    case 'saves':
      page = <SavesPage view={view} />;
      break;
    case 'settings':
      page = <SettingsPage view={view} prefs={prefs} setPrefs={setPrefs} />;
      break;
    default:
      page =
        phase === 'season_end' ? (
          <SeasonEnd view={view} onOffers={() => setTab('contract')} onSponsors={() => setTab('life')} />
        ) : (
          <Hub view={view} />
        );
  }
  return (
    <div className="shell">
      <a className="skip-link" href="#main">
        {t('a11y.skip_to_content')}
      </a>
      <aside className="rail">
        <div className="shirt" aria-label={`${me.first_name} ${me.last_name}, ${me.shirt_number}`}>
          <div className="name">{me.last_name}</div>
          <div className="number num">{me.shirt_number}</div>
          <div className="meta">
            {view.club.name}, {t('common.age', { age: me.age })}
          </div>
        </div>
        <nav aria-label={t('a11y.main_nav')}>
          {TABS.map((x) => (
            <button
              key={x}
              aria-current={tab === x ? 'page' : undefined}
              onClick={() => setTab(x)}
              data-testid={`nav-${x}`}
            >
              {t(`nav.${x}`)}
            </button>
          ))}
        </nav>
        <div className="date">
          {t('common.season_week', { season: view.date.season, week: view.date.week })}
        </div>
      </aside>
      {/* Scrollable region: focusable so keyboard users can scroll it. */}
      <main className="content" id="main" tabIndex={0} aria-label={t(`nav.${tab}`)}>
        <div className="page-in" key={tab}>
          {page}
        </div>
      </main>
    </div>
  );
}

/** Page opened from the title screen; "Back" takes the focus on arrival. */
function SubPage({ onBack, children }: { onBack: () => void; children: ReactNode }) {
  const { t } = useI18n();
  const back = useRef<HTMLButtonElement>(null);
  useFocusOnMount(back, { onlyIfLost: true });
  return (
    <main className="content" style={{ maxWidth: 1100, margin: '0 auto' }}>
      <button
        ref={back}
        className="btn btn-quiet"
        onClick={onBack}
        style={{ marginBottom: 16 }}
        aria-label={t('common.back')}
        data-testid="back"
      >
        ←
      </button>
      {children}
    </main>
  );
}

function Root({ prefs, setPrefs }: { prefs: UiPrefs; setPrefs: (p: UiPrefs) => void }) {
  const { view, send } = useGame();
  const [screen, setScreen] = useState<'title' | 'create' | 'load' | 'settings' | 'hof'>('title');
  // The engine may already hold a career (dev bridge, hot reload): the title
  // screen is still shown first and offers to continue it.
  const [entered, setEntered] = useState(false);
  // Background (Android home, call, closed window): ask the engine to write
  // the autosave now. It decides whether the current phase can be saved.
  const hasCareer = useRef(false);
  hasCareer.current = !!view && view.phase !== 'title';
  useEffect(
    () =>
      watchBackground(() => {
        if (hasCareer.current) void send({ type: 'suspend' });
      }),
    [send],
  );
  const inShell = entered && !!view && view.phase !== 'title';
  useBackHandler(
    () => {
      setScreen('title');
      return true;
    },
    !inShell && screen !== 'title',
  );
  const enter = () => setEntered(true);
  if (entered && view && view.phase !== 'title') {
    const exit = () => {
      setEntered(false);
      setScreen('title');
    };
    return (
      <>
        <EngineBanner onTitle={exit} />
        <Shell view={view} prefs={prefs} setPrefs={setPrefs} onExit={exit} />
      </>
    );
  }
  if (screen === 'create') return <CreateCareer onCancel={() => setScreen('title')} onCreated={enter} />;
  if (screen === 'load' || screen === 'settings' || screen === 'hof') {
    return (
      <SubPage onBack={() => setScreen('title')}>
        {screen === 'load' ? (
          <SavesPage view={null} onLoaded={enter} />
        ) : screen === 'hof' ? (
          <HallOfFamePage />
        ) : (
          <SettingsPage view={null} prefs={prefs} setPrefs={setPrefs} />
        )}
      </SubPage>
    );
  }
  return (
    <Title
      onNew={() => setScreen('create')}
      onLoad={() => setScreen('load')}
      onSettings={() => setScreen('settings')}
      onHallOfFame={() => setScreen('hof')}
      onEnter={enter}
    />
  );
}

export function App() {
  const [prefs, setPrefsState] = useState<UiPrefs>(loadPrefs);
  const setPrefs = (p: UiPrefs) => {
    setPrefsState(p);
    try {
      localStorage.setItem('fl.prefs', JSON.stringify(p));
    } catch {
      /* ignore */
    }
  };
  useEffect(() => {
    const root = document.documentElement;
    root.lang = prefs.lang;
    root.classList.toggle('reduced-motion', prefs.reducedMotion);
    root.classList.toggle('high-contrast', prefs.highContrast);
    root.style.fontSize = `${Math.round(16 * prefs.textScale)}px`;
    sound.configure({ volume: prefs.volume, muted: prefs.muted });
  }, [prefs]);
  return (
    <I18nProvider lang={prefs.lang as Lang}>
      <GameProvider>
        <Root prefs={prefs} setPrefs={setPrefs} />
        <Toasts />
        <Announcer />
        <BusyIndicator />
      </GameProvider>
    </I18nProvider>
  );
}

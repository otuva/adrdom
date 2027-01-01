import { Navigate, Route, Routes } from 'react-router';
import { FileScreen, RecordHome, TermsScreen, TopicScreen } from './RecordScreen';
import { RecordsProvider, useRecords } from './records';
import { Search } from './Search';
import { WaitingScreen } from './WaitingScreen';

/** The page opens on what waits for the owner, on the record when nothing
    does. */
function Home() {
  const owed = useRecords().page.waiting.work.some((w) => w.mover === 'owner');
  return <Navigate to={owed ? '/waiting' : '/record'} replace />;
}

export function App() {
  return (
    <RecordsProvider>
      <Routes>
        <Route path="/waiting" element={<WaitingScreen />} />
        <Route path="/record" element={<RecordHome />} />
        <Route path="/topic/:topic/:question?" element={<TopicScreen />} />
        <Route path="/terms/:term?" element={<TermsScreen />} />
        <Route path="/file/:file" element={<FileScreen />} />
        <Route path="*" element={<Home />} />
      </Routes>
      <Search />
    </RecordsProvider>
  );
}

import { useState } from 'react';
import { Routes, Route } from 'react-router-dom';
import { ThemeProvider, CssBaseline } from '@mui/material';
import { themes } from './theme';
import Home from './pages/Home';
import ChatPageA from './pages/chat/ChatPageA';
import ChatPageB from './pages/chat/ChatPageB';
import ChatPageC from './pages/chat/ChatPageC';
import NotFound from './pages/NotFound';
import AppLayout from './components/layout/AppLayout';

function App() {
  const [themeMode, setThemeMode] = useState<'light' | 'dark'>('light');

  const toggleTheme = () => {
    setThemeMode((prev) => (prev === 'light' ? 'dark' : 'light'));
  };

  return (
    <ThemeProvider theme={themes[themeMode]}>
      <CssBaseline />
      <Routes>
        <Route element={<AppLayout onToggleTheme={toggleTheme} themeMode={themeMode} />}>
          <Route path="/" element={<Home />} />
          <Route path="/chat/a" element={<ChatPageA />} />
          <Route path="/chat/b" element={<ChatPageB />} />
          <Route path="/chat/c" element={<ChatPageC />} />
          <Route path="*" element={<NotFound />} />
        </Route>
      </Routes>
    </ThemeProvider>
  );
}

export default App;

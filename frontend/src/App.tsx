import React, { useEffect } from 'react';
import { Header, ConfigEditor, ConfigPreview } from './components';
import { useConfigStore } from './store/configStore';
import './App.css';

const App: React.FC = () => {
  const { isDarkMode } = useConfigStore();

  useEffect(() => {
    document.documentElement.setAttribute(
      'data-theme',
      isDarkMode ? 'dark' : 'light'
    );
  }, [isDarkMode]);

  return (
    <div className="app">
      <Header />
      <main className="main-content">
        <div className="panel preview-panel">
          <ConfigPreview />
        </div>
        <div className="panel editor-panel">
          <ConfigEditor />
        </div>
      </main>
    </div>
  );
};

export default App;

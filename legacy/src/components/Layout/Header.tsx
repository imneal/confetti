import React from 'react';
import { Moon, Sun, RotateCcw } from 'lucide-react';
import { useConfigStore } from '../../store/configStore';
import { useConfig } from '../../hooks';
import { ConfigFormat, FORMAT_LABELS } from '../../types';
import styles from './Header.module.css';

export const Header: React.FC = () => {
  const { fileName, format, isDarkMode, toggleDarkMode } = useConfigStore();
  const { setFileName, setFormat, reset } = useConfig();

  const formats: ConfigFormat[] = ['env', 'json', 'yaml', 'toml'];

  return (
    <header className={styles.header}>
      <div className={styles.logo}>
        <span className={styles.logoIcon}>📜</span>
        <h1>Confetti</h1>
      </div>

      <div className={styles.controls}>
        <div className={styles.inputGroup}>
          <label htmlFor="fileName">File Name</label>
          <input
            id="fileName"
            type="text"
            value={fileName}
            onChange={(e) => setFileName(e.target.value)}
            placeholder="config"
            className={styles.input}
          />
        </div>

        <div className={styles.inputGroup}>
          <label htmlFor="format">Format</label>
          <select
            id="format"
            value={format}
            onChange={(e) => setFormat(e.target.value as ConfigFormat)}
            className={styles.select}
          >
            {formats.map((f) => (
              <option key={f} value={f}>
                {FORMAT_LABELS[f]}
              </option>
            ))}
          </select>
        </div>

        <button
          onClick={reset}
          className={styles.iconButton}
          title="Reset"
        >
          <RotateCcw size={18} />
        </button>

        <button
          onClick={toggleDarkMode}
          className={styles.iconButton}
          title={isDarkMode ? 'Light Mode' : 'Dark Mode'}
        >
          {isDarkMode ? <Sun size={18} /> : <Moon size={18} />}
        </button>
      </div>
    </header>
  );
};

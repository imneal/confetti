import React, { useCallback } from 'react';
import { Highlight, themes } from 'prism-react-renderer';
import { Copy, Download, Check } from 'lucide-react';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { save } from '@tauri-apps/plugin-dialog';
import { writeTextFile } from '@tauri-apps/plugin-fs';
import { useConfigStore } from '../../store/configStore';
import { FORMAT_EXTENSIONS, type ConfigFormat } from '../../types';
import styles from './ConfigPreview.module.css';

const getLanguage = (format: string): string => {
  switch (format) {
    case 'json':
      return 'json';
    case 'yaml':
      return 'yaml';
    case 'toml':
      return 'toml';
    case 'env':
      return 'bash';
    default:
      return 'text';
  }
};

const getFileName = (format: ConfigFormat, fileName: string): string => {
  const defaultFileName = format === 'env' ? '' : 'config';
  if (fileName) {
    return `${fileName}${FORMAT_EXTENSIONS[format]}`;
  }
  return `${defaultFileName}${FORMAT_EXTENSIONS[format]}`;
};

export const ConfigPreview: React.FC = () => {
  const { fileName, format, previewContent, isDarkMode } = useConfigStore();
  const [copied, setCopied] = React.useState(false);

  const fullFileName = getFileName(format, fileName);

  const handleCopy = useCallback(async () => {
    try {
      await writeText(previewContent);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (error) {
      console.error('Failed to copy:', error);
      navigator.clipboard.writeText(previewContent);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    }
  }, [previewContent]);

  const handleDownload = useCallback(async () => {
    try {
      const filePath = await save({
        defaultPath: fullFileName,
        filters: [
          {
            name: format.toUpperCase(),
            extensions: [format === 'env' ? 'env' : format],
          },
        ],
      });

      if (filePath) {
        await writeTextFile(filePath, previewContent);
      }
    } catch (error) {
      console.error('Failed to save file:', error);
      const blob = new Blob([previewContent], { type: 'text/plain' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = fullFileName;
      a.click();
      URL.revokeObjectURL(url);
    }
  }, [previewContent, fullFileName, format]);

  const theme = isDarkMode ? themes.nightOwl : themes.github;
  const language = getLanguage(format);

  return (
    <div className={styles.preview}>
      <div className={styles.toolbar}>
        <div className={styles.fileInfo}>
          <span className={styles.fileName}>{fullFileName}</span>
        </div>
        <div className={styles.actions}>
          <button
            onClick={handleCopy}
            className={styles.actionButton}
            disabled={!previewContent}
            title="Copy to clipboard"
          >
            {copied ? <Check size={18} /> : <Copy size={18} />}
            <span>{copied ? 'Copied!' : 'Copy'}</span>
          </button>
          <button
            onClick={handleDownload}
            className={styles.actionButton}
            disabled={!previewContent}
            title="Save file"
          >
            <Download size={18} />
            <span>Save</span>
          </button>
        </div>
      </div>

      <div className={styles.codeContainer}>
        {previewContent ? (
          <Highlight theme={theme} code={previewContent} language={language}>
            {({ className, style, tokens, getLineProps, getTokenProps }) => (
              <pre className={`${className} ${styles.code}`} style={style}>
                {tokens.map((line, i) => (
                  <div key={i} {...getLineProps({ line })}>
                    <span className={styles.lineNumber}>{i + 1}</span>
                    <span className={styles.lineContent}>
                      {line.map((token, key) => (
                        <span key={key} {...getTokenProps({ token })} />
                      ))}
                    </span>
                  </div>
                ))}
              </pre>
            )}
          </Highlight>
        ) : (
          <div className={styles.emptyState}>
            <p>Preview will appear here as you add fields</p>
          </div>
        )}
      </div>
    </div>
  );
};

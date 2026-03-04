import React, { useCallback, useState, useRef } from 'react';
import { Plus, Upload, ClipboardPaste } from 'lucide-react';
import { useConfig } from '../../hooks';
import { FieldRow } from './FieldRow';
import { getFileNameFromPath } from '../../utils';
import styles from './ConfigEditor.module.css';

export const ConfigEditor: React.FC = () => {
  const {
    fields,
    errors,
    addField,
    updateField,
    removeField,
    addNestedField,
    importContent,
  } = useConfig();
  const [isDragging, setIsDragging] = useState(false);
  const [showPasteModal, setShowPasteModal] = useState(false);
  const [pasteContent, setPasteContent] = useState('');
  const fileInputRef = useRef<HTMLInputElement>(null);

  const handleAddField = useCallback(() => {
    addField();
  }, [addField]);

  const handleFileImport = useCallback(
    async (file: File) => {
      const content = await file.text();
      const fileName = getFileNameFromPath(file.name);
      await importContent(content, fileName);
    },
    [importContent]
  );

  const handleFileInputChange = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      const file = e.target.files?.[0];
      if (file) {
        handleFileImport(file);
      }
      e.target.value = '';
    },
    [handleFileImport]
  );

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  }, []);

  const handleDragLeave = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
  }, []);

  const handleDrop = useCallback(
    async (e: React.DragEvent) => {
      e.preventDefault();
      setIsDragging(false);

      const file = e.dataTransfer.files[0];
      if (file) {
        await handleFileImport(file);
      }
    },
    [handleFileImport]
  );

  const handlePaste = useCallback(async () => {
    if (pasteContent.trim()) {
      await importContent(pasteContent.trim());
      setPasteContent('');
      setShowPasteModal(false);
    }
  }, [pasteContent, importContent]);

  return (
    <div
      className={`${styles.editor} ${isDragging ? styles.dragging : ''}`}
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      <div className={styles.toolbar}>
        <h2>Config Editor</h2>
        <div className={styles.toolbarActions}>
          <button
            onClick={handleAddField}
            className={styles.addButton}
            title="Add field"
          >
            <Plus size={18} />
            <span>Add Field</span>
          </button>

          <button
            onClick={() => fileInputRef.current?.click()}
            className={styles.importButton}
            title="Import file"
          >
            <Upload size={18} />
            <span>Import</span>
          </button>

          <button
            onClick={() => setShowPasteModal(true)}
            className={styles.pasteButton}
            title="Paste content"
          >
            <ClipboardPaste size={18} />
            <span>Paste</span>
          </button>

          <input
            ref={fileInputRef}
            type="file"
            accept=".env,.json,.yaml,.yml,.toml"
            onChange={handleFileInputChange}
            className={styles.hiddenInput}
          />
        </div>
      </div>

      <div className={styles.fieldsContainer}>
        {fields.length === 0 ? (
          <div className={styles.emptyState}>
            <p>
              No fields yet. Click "Add Field" or drag & drop a config file to
              get started.
            </p>
          </div>
        ) : (
          fields.map((field) => (
            <FieldRow
              key={field.id}
              field={field}
              onUpdate={updateField}
              onRemove={removeField}
              onAddNested={addNestedField}
              errors={errors}
            />
          ))
        )}
      </div>

      {isDragging && (
        <div className={styles.dropOverlay}>
          <Upload size={48} />
          <p>Drop file here to import</p>
        </div>
      )}

      {showPasteModal && (
        <div
          className={styles.modalOverlay}
          onClick={() => setShowPasteModal(false)}
        >
          <div className={styles.modal} onClick={(e) => e.stopPropagation()}>
            <h3>Paste Config Content</h3>
            <textarea
              value={pasteContent}
              onChange={(e) => setPasteContent(e.target.value)}
              placeholder="Paste your config content here..."
              className={styles.pasteTextarea}
              autoFocus
            />
            <div className={styles.modalActions}>
              <button
                onClick={() => setShowPasteModal(false)}
                className={styles.cancelButton}
              >
                Cancel
              </button>
              <button onClick={handlePaste} className={styles.confirmButton}>
                Import
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};

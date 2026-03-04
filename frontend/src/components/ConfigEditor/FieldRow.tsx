import React, { useCallback, useMemo } from 'react';
import { Plus, Trash2, AlertCircle, AlertTriangle } from 'lucide-react';
import type { ConfigField, ValueType, ValidationError } from '../../types';
import { FORMAT_SUPPORTED_TYPES } from '../../types';
import { useConfigStore } from '../../store/configStore';
import styles from './FieldRow.module.css';

interface FieldRowProps {
  field: ConfigField;
  depth?: number;
  onUpdate: (id: string, updates: Partial<ConfigField>) => void;
  onRemove: (id: string) => void;
  onAddNested: (parentId: string) => void;
  errors: ValidationError[];
  isArrayItem?: boolean;
  arrayIndex?: number;
}

export const FieldRow: React.FC<FieldRowProps> = ({
  field,
  depth = 0,
  onUpdate,
  onRemove,
  onAddNested,
  errors,
  isArrayItem = false,
  arrayIndex,
}) => {
  const { format } = useConfigStore();

  const supportedTypes = useMemo(
    () => FORMAT_SUPPORTED_TYPES[format],
    [format]
  );

  const fieldErrors = useMemo(
    () => errors.filter((e) => e.fieldId === field.id),
    [errors, field.id]
  );

  const hasError = fieldErrors.some((e) => e.type === 'error');
  const hasWarning = fieldErrors.some((e) => e.type === 'warning');

  const handleKeyChange = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      onUpdate(field.id, { key: e.target.value });
    },
    [field.id, onUpdate]
  );

  const handleTypeChange = useCallback(
    (e: React.ChangeEvent<HTMLSelectElement>) => {
      const newType = e.target.value as ValueType;
      onUpdate(field.id, {
        valueType: newType,
        value: newType === 'boolean' ? false : newType === 'number' ? 0 : '',
        children: newType === 'object' || newType === 'array' ? [] : undefined,
        arrayItemType: newType === 'array' ? 'string' : undefined,
      });
    },
    [field.id, onUpdate]
  );

  const handleArrayItemTypeChange = useCallback(
    (e: React.ChangeEvent<HTMLSelectElement>) => {
      const newItemType = e.target.value as ValueType;
      onUpdate(field.id, {
        arrayItemType: newItemType,
        children: [],
      });
    },
    [field.id, onUpdate]
  );

  const handleValueChange = useCallback(
    (e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>) => {
      let value: string | number | boolean = e.target.value;

      if (field.valueType === 'number') {
        value = parseFloat(e.target.value) || 0;
      } else if (field.valueType === 'boolean') {
        value = e.target.value === 'true';
      }

      onUpdate(field.id, { value });
    },
    [field.id, field.valueType, onUpdate]
  );

  const canAddNested =
    field.valueType === 'object' || field.valueType === 'array';

  const renderValueInput = () => {
    if (field.valueType === 'object' || field.valueType === 'array') {
      return null;
    }

    if (field.valueType === 'boolean') {
      return (
        <select
          value={String(field.value)}
          onChange={handleValueChange}
          className={styles.select}
        >
          <option value="true">true</option>
          <option value="false">false</option>
        </select>
      );
    }

    return (
      <input
        type={field.valueType === 'number' ? 'number' : 'text'}
        value={String(field.value ?? '')}
        onChange={handleValueChange}
        placeholder="Value"
        className={styles.input}
      />
    );
  };

  return (
    <div className={styles.fieldContainer}>
      <div
        className={`${styles.fieldRow} ${hasError ? styles.hasError : ''} ${hasWarning ? styles.hasWarning : ''}`}
      >
        {isArrayItem ? (
          <>
            <span className={styles.arrayIndex}>[{arrayIndex}]</span>
            <span className={styles.itemTypeLabel}>{field.valueType}</span>
          </>
        ) : (
          <input
            type="text"
            value={field.key}
            onChange={handleKeyChange}
            placeholder="Key"
            className={`${styles.input} ${styles.keyInput}`}
          />
        )}

        {isArrayItem ? (
          <span className={styles.arrayLabel}>{field.valueType}</span>
        ) : (
          <select
            value={field.valueType}
            onChange={handleTypeChange}
            className={styles.select}
          >
            {supportedTypes.map((type) => (
              <option key={type} value={type}>
                {type}
              </option>
            ))}
          </select>
        )}

        {field.valueType === 'array' && !isArrayItem && (
          <>
          <span>{'of'}</span>
          <select
            value={field.arrayItemType || field.children?.[0]?.valueType || 'string'}
            onChange={handleArrayItemTypeChange}
            className={styles.select}
            title="Array item type"
          >
            {supportedTypes.map((type) => (
              <option key={type} value={type}>
                {`${type}`}
              </option>
            ))}
          </select>
          </>
        )}

        {renderValueInput()}

        <div className={styles.actions}>
          {canAddNested && (
            <button
              onClick={() => onAddNested(field.id)}
              className={styles.actionButton}
              title={
                field.valueType === 'array' ? 'Add item' : 'Add nested field'
              }
            >
              <Plus size={16} />
              <Plus size={12} className={styles.plusPlus} />
            </button>
          )}

          <button
            onClick={() => onRemove(field.id)}
            className={`${styles.actionButton} ${styles.deleteButton}`}
            title="Remove field"
          >
            <Trash2 size={16} />
          </button>
        </div>

        {(hasError || hasWarning) && (
          <div className={styles.errorIcon}>
            {hasError ? (
              <AlertCircle size={16} className={styles.errorIconRed} />
            ) : (
              <AlertTriangle size={16} className={styles.errorIconYellow} />
            )}
          </div>
        )}
      </div>

      {fieldErrors.length > 0 && (
        <div
          className={styles.errorMessages}
        >
          {fieldErrors.map((error, index) => (
            <span
              key={index}
              className={
                error.type === 'error' ? styles.errorText : styles.warningText
              }
            >
              {error.message}
            </span>
          ))}
        </div>
      )}

      {field.children && field.children.length > 0 && (
        <div className={styles.children}>
          {field.children.map((child, index) => (
            <FieldRow
              key={child.id}
              field={child}
              depth={depth + 1}
              onUpdate={onUpdate}
              onRemove={onRemove}
              onAddNested={onAddNested}
              errors={errors}
              isArrayItem={field.valueType === 'array'}
              arrayIndex={field.valueType === 'array' ? index : undefined}
            />
          ))}
        </div>
      )}
    </div>
  );
};

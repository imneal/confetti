import { useCallback, useEffect } from 'react';
import { useConfigStore } from '../store/configStore';
import type { ConfigField, ValidationError } from '../types';
import { FORMAT_SUPPORTED_TYPES } from '../types';
import { isValidKey } from '../utils';
import { api } from '../api';

export const useConfig = () => {
  const {
    fileName,
    format,
    fields,
    errors,
    setFileName,
    setFormat,
    setFields,
    addField,
    updateField,
    removeField,
    addNestedField,
    setErrors,
    setPreviewContent,
    reset,
  } = useConfigStore();

  const validateFields = useCallback(
    (fieldsToValidate: ConfigField[]): ValidationError[] => {
      const validationErrors: ValidationError[] = [];
      const keys = new Set<string>();

      const validateRecursive = (
        fields: ConfigField[],
        parentPath: string = '',
        isArrayChildren: boolean = false
      ) => {
        for (const field of fields) {
          const fullPath = parentPath
            ? `${parentPath}.${field.key}`
            : field.key;

          // Skip key validation for array items (they have numeric keys like "0", "1", ...)
          if (!isArrayChildren) {
            if (field.key && keys.has(fullPath)) {
              validationErrors.push({
                fieldId: field.id,
                type: 'error',
                message: `Duplicate key: "${field.key}"`,
              });
            } else if (field.key) {
              keys.add(fullPath);
            }

            const keyValidation = isValidKey(field.key, format);
            if (field.key && keyValidation.warning) {
              validationErrors.push({
                fieldId: field.id,
                type: 'warning',
                message: keyValidation.warning,
              });
            }
          }

          if (
            format !== 'env' &&
            !FORMAT_SUPPORTED_TYPES[format].includes(field.valueType)
          ) {
            validationErrors.push({
              fieldId: field.id,
              type: 'error',
              message: `Type "${field.valueType}" is not supported in ${format.toUpperCase()} format`,
            });
          }

          if (field.children) {
            validateRecursive(
              field.children,
              fullPath,
              field.valueType === 'array'
            );
          }
        }
      };

      validateRecursive(fieldsToValidate);
      return validationErrors;
    },
    [format]
  );

  const serializeFields = useCallback(
    async (fieldsToSerialize: ConfigField[]): Promise<string> => {
      try {
        const result = await api.serialize(fieldsToSerialize, format);
        if (result.success && result.content) {
          return result.content;
        }
        return '';
      } catch (error) {
        console.error('Serialize error:', error);
        return '';
      }
    },
    [format]
  );

  const parseContent = useCallback(
    async (
      content: string,
      contentFormat?: string
    ): Promise<ConfigField[]> => {
      try {
        const result = await api.parse(content, contentFormat || format);
        if (result.success && result.fields) {
          return result.fields;
        }
        return [];
      } catch (error) {
        console.error('Parse error:', error);
        return [];
      }
    },
    [format]
  );

  const detectFormat = useCallback(
    async (content: string): Promise<string | null> => {
      try {
        const result = await api.detect(content);
        return result.format;
      } catch (error) {
        console.error('Detect format error:', error);
        return null;
      }
    },
    []
  );

  const importContent = useCallback(
    async (content: string, importedFileName?: string) => {
      const detected = await detectFormat(content);
      if (detected) {
        setFormat(detected as typeof format);
      }

      const parsedFields = await parseContent(content, detected || format);
      setFields(parsedFields);

      if (importedFileName) {
        setFileName(importedFileName);
      }

      const validationErrors = validateFields(parsedFields);
      setErrors(validationErrors);
    },
    [
      detectFormat,
      parseContent,
      setFormat,
      setFields,
      setFileName,
      validateFields,
      setErrors,
      format,
    ]
  );

  useEffect(() => {
    const updatePreview = async () => {
      if (fields.length === 0) {
        setPreviewContent('');
        return;
      }

      const content = await serializeFields(fields);
      setPreviewContent(content);

      const validationErrors = validateFields(fields);
      setErrors(validationErrors);
    };

    updatePreview();
  }, [fields, format, serializeFields, validateFields, setPreviewContent, setErrors]);

  return {
    fileName,
    format,
    fields,
    errors,
    setFileName,
    setFormat,
    setFields,
    addField,
    updateField,
    removeField,
    addNestedField,
    importContent,
    parseContent,
    serializeFields,
    reset,
  };
};

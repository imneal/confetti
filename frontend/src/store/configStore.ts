import { create } from 'zustand';
import type { ConfigField, ConfigFormat, ValidationError } from '../types';
import { generateId } from '../utils/helpers';

interface ConfigStore {
  fileName: string;
  format: ConfigFormat;
  fields: ConfigField[];
  errors: ValidationError[];
  isDarkMode: boolean;
  previewContent: string;

  setFileName: (name: string) => void;
  setFormat: (format: ConfigFormat) => void;
  setFields: (fields: ConfigField[]) => void;
  addField: (parentId?: string) => void;
  updateField: (id: string, updates: Partial<ConfigField>) => void;
  removeField: (id: string) => void;
  addNestedField: (parentId: string) => void;
  setErrors: (errors: ValidationError[]) => void;
  toggleDarkMode: () => void;
  setPreviewContent: (content: string) => void;
  reset: () => void;
}

const convertFieldToEnv = (
  field: ConfigField,
  prefix?: string
): ConfigField[] => {
  const fullKey = prefix
    ? `${prefix}_${field.key}`.toUpperCase()
    : field.key.toUpperCase();

  if (field.valueType === 'object' && field.children) {
    return field.children.flatMap((child) => convertFieldToEnv(child, fullKey));
  }

  if (field.valueType === 'array' && field.children) {
    const values = field.children
      .map((child) => {
        if (typeof child.value === 'number') {
          return Number.isInteger(child.value)
            ? String(child.value)
            : String(child.value);
        }
        return String(child.value ?? '');
      })
      .join(',');

    return [
      {
        id: field.id,
        key: fullKey,
        valueType: 'string',
        value: values,
        children: undefined,
      },
    ];
  }

  let stringValue: string;
  if (typeof field.value === 'number') {
    stringValue = Number.isInteger(field.value)
      ? String(field.value)
      : String(field.value);
  } else if (typeof field.value === 'boolean') {
    stringValue = String(field.value);
  } else {
    stringValue = String(field.value ?? '');
  }

  return [
    {
      id: field.id,
      key: fullKey,
      valueType: 'string',
      value: stringValue,
      children: undefined,
    },
  ];
};

const convertFieldsToEnv = (fields: ConfigField[]): ConfigField[] => {
  return fields.flatMap((field) => convertFieldToEnv(field));
};

const findAndUpdateField = (
  fields: ConfigField[],
  id: string,
  updater: (field: ConfigField) => ConfigField | null
): ConfigField[] => {
  return fields.reduce<ConfigField[]>((acc, field) => {
    if (field.id === id) {
      const updated = updater(field);
      if (updated) acc.push(updated);
    } else {
      const newField = { ...field };
      if (field.children) {
        newField.children = findAndUpdateField(field.children, id, updater);
      }
      acc.push(newField);
    }
    return acc;
  }, []);
};

const findFieldById = (
  fields: ConfigField[],
  id: string
): ConfigField | null => {
  for (const field of fields) {
    if (field.id === id) return field;
    if (field.children) {
      const found = findFieldById(field.children, id);
      if (found) return found;
    }
  }
  return null;
};

const addChildToField = (
  fields: ConfigField[],
  parentId: string,
  newChild: ConfigField
): ConfigField[] => {
  return fields.map((field) => {
    if (field.id === parentId) {
      return {
        ...field,
        children: [...(field.children || []), newChild],
      };
    }
    if (field.children) {
      return {
        ...field,
        children: addChildToField(field.children, parentId, newChild),
      };
    }
    return field;
  });
};

export const useConfigStore = create<ConfigStore>((set, get) => ({
  fileName: 'config',
  format: 'json',
  fields: [],
  errors: [],
  isDarkMode: window.matchMedia('(prefers-color-scheme: dark)').matches,
  previewContent: '',

  setFileName: (name) => set({ fileName: name || '' }),

  setFormat: (format) => {
    const currentFields = get().fields;

    if (format === 'env' && currentFields.length > 0) {
      const convertedFields = convertFieldsToEnv(currentFields);
      set({ format, fields: convertedFields });
    } else {
      set({ format });
    }
  },

  setFields: (fields) => set({ fields }),

  addField: (parentId) => {
    const newField: ConfigField = {
      id: generateId(),
      key: '',
      valueType: 'string',
      value: '',
      children: undefined,
    };

    if (parentId) {
      set({ fields: addChildToField(get().fields, parentId, newField) });
    } else {
      set({ fields: [...get().fields, newField] });
    }
  },

  updateField: (id, updates) => {
    set({
      fields: findAndUpdateField(get().fields, id, (field) => ({
        ...field,
        ...updates,
        children:
          updates.valueType === 'object' || updates.valueType === 'array'
            ? field.children || []
            : updates.valueType !== field.valueType
              ? undefined
              : field.children,
      })),
    });
  },

  removeField: (id) => {
    set({
      fields: findAndUpdateField(get().fields, id, () => null),
    });
  },

  addNestedField: (parentId) => {
    const parent = findFieldById(get().fields, parentId);
    if (!parent) return;

    const itemType = parent.valueType === 'array' && parent.arrayItemType
      ? parent.arrayItemType
      : 'string';

    const newField: ConfigField = {
      id: generateId(),
      key: '',
      valueType: itemType,
      value: itemType === 'boolean' ? false : itemType === 'number' ? 0 : '',
      children: itemType === 'object' || itemType === 'array' ? [] : undefined,
      arrayItemType: itemType === 'array' ? 'string' : undefined,
    };

    set({ fields: addChildToField(get().fields, parentId, newField) });
  },

  setErrors: (errors) => set({ errors }),

  toggleDarkMode: () => set({ isDarkMode: !get().isDarkMode }),

  setPreviewContent: (content) => set({ previewContent: content }),

  reset: () =>
    set({
      fileName: 'config',
      format: 'json',
      fields: [],
      errors: [],
      previewContent: '',
    }),
}));

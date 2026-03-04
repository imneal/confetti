import { describe, it, expect, beforeEach } from 'vitest';
import { useConfigStore } from '../store/configStore';
import type { ConfigField } from '../types';

describe('configStore', () => {
  beforeEach(() => {
    useConfigStore.getState().reset();
  });

  describe('initial state', () => {
    it('should have default values', () => {
      const state = useConfigStore.getState();
      expect(state.fileName).toBe('config');
      expect(state.format).toBe('json');
      expect(state.fields).toEqual([]);
      expect(state.errors).toEqual([]);
      expect(state.previewContent).toBe('');
    });
  });

  describe('setFileName', () => {
    it('should update fileName', () => {
      useConfigStore.getState().setFileName('myconfig');
      expect(useConfigStore.getState().fileName).toBe('myconfig');
    });

    it('should handle empty string', () => {
      useConfigStore.getState().setFileName('');
      expect(useConfigStore.getState().fileName).toBe('');
    });
  });

  describe('setFormat', () => {
    it('should update format', () => {
      useConfigStore.getState().setFormat('yaml');
      expect(useConfigStore.getState().format).toBe('yaml');
    });

    it('should convert fields to ENV format when switching to env', () => {
      const fields: ConfigField[] = [
        {
          id: '1',
          key: 'database',
          valueType: 'object',
          value: '',
          children: [
            {
              id: '2',
              key: 'host',
              valueType: 'string',
              value: 'localhost',
            },
          ],
        },
      ];
      useConfigStore.getState().setFields(fields);
      useConfigStore.getState().setFormat('env');

      const state = useConfigStore.getState();
      expect(state.format).toBe('env');
      expect(state.fields.length).toBe(1);
      expect(state.fields[0].key).toBe('DATABASE_HOST');
    });
  });

  describe('setFields', () => {
    it('should set fields array', () => {
      const fields: ConfigField[] = [
        { id: '1', key: 'name', valueType: 'string', value: 'test' },
      ];
      useConfigStore.getState().setFields(fields);
      expect(useConfigStore.getState().fields).toEqual(fields);
    });
  });

  describe('addField', () => {
    it('should add a new field at root level', () => {
      useConfigStore.getState().addField();
      const fields = useConfigStore.getState().fields;
      expect(fields.length).toBe(1);
      expect(fields[0].key).toBe('');
      expect(fields[0].valueType).toBe('string');
    });

    it('should add field as child when parentId is provided', () => {
      const parentField: ConfigField = {
        id: 'parent1',
        key: 'parent',
        valueType: 'object',
        value: '',
        children: [],
      };
      useConfigStore.getState().setFields([parentField]);
      useConfigStore.getState().addField('parent1');

      const fields = useConfigStore.getState().fields;
      expect(fields[0].children?.length).toBe(1);
    });
  });

  describe('updateField', () => {
    beforeEach(() => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'name', valueType: 'string', value: 'test' },
      ]);
    });

    it('should update field key', () => {
      useConfigStore.getState().updateField('1', { key: 'newName' });
      expect(useConfigStore.getState().fields[0].key).toBe('newName');
    });

    it('should update field value', () => {
      useConfigStore.getState().updateField('1', { value: 'newValue' });
      expect(useConfigStore.getState().fields[0].value).toBe('newValue');
    });

    it('should update field valueType', () => {
      useConfigStore.getState().updateField('1', { valueType: 'number', value: 42 });
      expect(useConfigStore.getState().fields[0].valueType).toBe('number');
    });

    it('should initialize children when changing to object type', () => {
      useConfigStore.getState().updateField('1', { valueType: 'object' });
      expect(useConfigStore.getState().fields[0].children).toEqual([]);
    });
  });

  describe('removeField', () => {
    it('should remove field by id', () => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'a', valueType: 'string', value: '' },
        { id: '2', key: 'b', valueType: 'string', value: '' },
      ]);
      useConfigStore.getState().removeField('1');
      const fields = useConfigStore.getState().fields;
      expect(fields.length).toBe(1);
      expect(fields[0].id).toBe('2');
    });

    it('should remove nested field', () => {
      useConfigStore.getState().setFields([
        {
          id: '1',
          key: 'parent',
          valueType: 'object',
          value: '',
          children: [
            { id: '2', key: 'child1', valueType: 'string', value: '' },
            { id: '3', key: 'child2', valueType: 'string', value: '' },
          ],
        },
      ]);
      useConfigStore.getState().removeField('2');
      expect(useConfigStore.getState().fields[0].children?.length).toBe(1);
    });
  });

  describe('addNestedField', () => {
    it('should add child to object field', () => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'obj', valueType: 'object', value: '', children: [] },
      ]);
      useConfigStore.getState().addNestedField('1');
      expect(useConfigStore.getState().fields[0].children?.length).toBe(1);
    });

    it('should add child to array field with correct type', () => {
      useConfigStore.getState().setFields([
        {
          id: '1',
          key: 'arr',
          valueType: 'array',
          value: '',
          children: [],
          arrayItemType: 'number',
        },
      ]);
      useConfigStore.getState().addNestedField('1');
      const child = useConfigStore.getState().fields[0].children?.[0];
      expect(child?.valueType).toBe('number');
      expect(child?.value).toBe(0);
    });

    it('should default to string type if no arrayItemType', () => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'arr', valueType: 'array', value: '', children: [] },
      ]);
      useConfigStore.getState().addNestedField('1');
      const child = useConfigStore.getState().fields[0].children?.[0];
      expect(child?.valueType).toBe('string');
    });
  });

  describe('setErrors', () => {
    it('should set validation errors', () => {
      const errors = [
        { fieldId: '1', type: 'error' as const, message: 'Duplicate key' },
      ];
      useConfigStore.getState().setErrors(errors);
      expect(useConfigStore.getState().errors).toEqual(errors);
    });
  });

  describe('toggleDarkMode', () => {
    it('should toggle dark mode', () => {
      const initial = useConfigStore.getState().isDarkMode;
      useConfigStore.getState().toggleDarkMode();
      expect(useConfigStore.getState().isDarkMode).toBe(!initial);
    });
  });

  describe('reset', () => {
    it('should reset all state to defaults', () => {
      useConfigStore.getState().setFileName('custom');
      useConfigStore.getState().setFormat('yaml');
      useConfigStore.getState().setFields([
        { id: '1', key: 'test', valueType: 'string', value: '' },
      ]);

      useConfigStore.getState().reset();

      const state = useConfigStore.getState();
      expect(state.fileName).toBe('config');
      expect(state.format).toBe('json');
      expect(state.fields).toEqual([]);
    });
  });
});

describe('configStore edge cases', () => {
  beforeEach(() => {
    useConfigStore.getState().reset();
  });

  it('should handle deeply nested structures', () => {
    const deepField: ConfigField = {
      id: '1',
      key: 'level1',
      valueType: 'object',
      value: '',
      children: [
        {
          id: '2',
          key: 'level2',
          valueType: 'object',
          value: '',
          children: [
            { id: '3', key: 'deep', valueType: 'string', value: 'value' },
          ],
        },
      ],
    };
    useConfigStore.getState().setFields([deepField]);
    useConfigStore.getState().updateField('3', { value: 'newValue' });
    
    const fields = useConfigStore.getState().fields;
    expect(fields[0].children?.[0].children?.[0].value).toBe('newValue');
  });

  it('should handle zero and negative numbers', () => {
    useConfigStore.getState().setFields([
      { id: '1', key: 'zero', valueType: 'number', value: 0 },
      { id: '2', key: 'negative', valueType: 'number', value: -42 },
    ]);
    expect(useConfigStore.getState().fields[0].value).toBe(0);
    expect(useConfigStore.getState().fields[1].value).toBe(-42);
  });
});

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

    it('should flatten nested objects when converting to env', () => {
      const fields: ConfigField[] = [
        {
          id: '1',
          key: 'server',
          valueType: 'object',
          value: '',
          children: [
            {
              id: '2',
              key: 'database',
              valueType: 'object',
              value: '',
              children: [
                {
                  id: '3',
                  key: 'port',
                  valueType: 'number',
                  value: 5432,
                },
              ],
            },
          ],
        },
      ];
      useConfigStore.getState().setFields(fields);
      useConfigStore.getState().setFormat('env');

      const state = useConfigStore.getState();
      expect(state.fields[0].key).toBe('SERVER_DATABASE_PORT');
    });

    it('should convert arrays to comma-separated values for env', () => {
      const fields: ConfigField[] = [
        {
          id: '1',
          key: 'hosts',
          valueType: 'array',
          value: '',
          children: [
            { id: '2', key: '0', valueType: 'string', value: 'host1' },
            { id: '3', key: '1', valueType: 'string', value: 'host2' },
          ],
        },
      ];
      useConfigStore.getState().setFields(fields);
      useConfigStore.getState().setFormat('env');

      const state = useConfigStore.getState();
      expect(state.fields[0].key).toBe('HOSTS');
      expect(state.fields[0].value).toBe('host1,host2');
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

    it('should replace existing fields', () => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'old', valueType: 'string', value: 'value' },
      ]);
      useConfigStore.getState().setFields([
        { id: '2', key: 'new', valueType: 'string', value: 'value' },
      ]);
      expect(useConfigStore.getState().fields.length).toBe(1);
      expect(useConfigStore.getState().fields[0].key).toBe('new');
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

    it('should add multiple fields', () => {
      useConfigStore.getState().addField();
      useConfigStore.getState().addField();
      useConfigStore.getState().addField();
      expect(useConfigStore.getState().fields.length).toBe(3);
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
      expect(useConfigStore.getState().fields[0].value).toBe(42);
    });

    it('should initialize children when changing to object type', () => {
      useConfigStore.getState().updateField('1', { valueType: 'object' });
      expect(useConfigStore.getState().fields[0].children).toEqual([]);
    });

    it('should initialize children when changing to array type', () => {
      useConfigStore.getState().updateField('1', { valueType: 'array' });
      expect(useConfigStore.getState().fields[0].children).toEqual([]);
    });

    it('should clear children when changing from object to primitive', () => {
      useConfigStore.getState().setFields([
        {
          id: '1',
          key: 'obj',
          valueType: 'object',
          value: '',
          children: [{ id: '2', key: 'child', valueType: 'string', value: '' }],
        },
      ]);
      useConfigStore.getState().updateField('1', { valueType: 'string' });
      expect(useConfigStore.getState().fields[0].children).toBeUndefined();
    });

    it('should update nested field', () => {
      useConfigStore.getState().setFields([
        {
          id: '1',
          key: 'parent',
          valueType: 'object',
          value: '',
          children: [{ id: '2', key: 'child', valueType: 'string', value: 'old' }],
        },
      ]);
      useConfigStore.getState().updateField('2', { value: 'new' });
      expect(useConfigStore.getState().fields[0].children?.[0].value).toBe('new');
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
      expect(useConfigStore.getState().fields[0].children?.[0].id).toBe('3');
    });

    it('should handle removing non-existent field', () => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'a', valueType: 'string', value: '' },
      ]);
      useConfigStore.getState().removeField('non-existent');
      expect(useConfigStore.getState().fields.length).toBe(1);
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

    it('should add object child to array with object arrayItemType', () => {
      useConfigStore.getState().setFields([
        {
          id: '1',
          key: 'arr',
          valueType: 'array',
          value: '',
          children: [],
          arrayItemType: 'object',
        },
      ]);
      useConfigStore.getState().addNestedField('1');
      const child = useConfigStore.getState().fields[0].children?.[0];
      expect(child?.valueType).toBe('object');
      expect(child?.children).toEqual([]);
    });

    it('should add boolean child with false default', () => {
      useConfigStore.getState().setFields([
        {
          id: '1',
          key: 'arr',
          valueType: 'array',
          value: '',
          children: [],
          arrayItemType: 'boolean',
        },
      ]);
      useConfigStore.getState().addNestedField('1');
      const child = useConfigStore.getState().fields[0].children?.[0];
      expect(child?.valueType).toBe('boolean');
      expect(child?.value).toBe(false);
    });

    it('should default to string type if no arrayItemType', () => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'arr', valueType: 'array', value: '', children: [] },
      ]);
      useConfigStore.getState().addNestedField('1');
      const child = useConfigStore.getState().fields[0].children?.[0];
      expect(child?.valueType).toBe('string');
    });

    it('should not add child if parent not found', () => {
      useConfigStore.getState().setFields([
        { id: '1', key: 'obj', valueType: 'object', value: '', children: [] },
      ]);
      useConfigStore.getState().addNestedField('non-existent');
      expect(useConfigStore.getState().fields[0].children?.length).toBe(0);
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

    it('should replace existing errors', () => {
      useConfigStore.getState().setErrors([
        { fieldId: '1', type: 'error' as const, message: 'Old error' },
      ]);
      useConfigStore.getState().setErrors([
        { fieldId: '2', type: 'warning' as const, message: 'New warning' },
      ]);
      expect(useConfigStore.getState().errors.length).toBe(1);
      expect(useConfigStore.getState().errors[0].fieldId).toBe('2');
    });
  });

  describe('toggleDarkMode', () => {
    it('should toggle dark mode', () => {
      const initial = useConfigStore.getState().isDarkMode;
      useConfigStore.getState().toggleDarkMode();
      expect(useConfigStore.getState().isDarkMode).toBe(!initial);
      useConfigStore.getState().toggleDarkMode();
      expect(useConfigStore.getState().isDarkMode).toBe(initial);
    });
  });

  describe('setPreviewContent', () => {
    it('should set preview content', () => {
      useConfigStore.getState().setPreviewContent('{"key": "value"}');
      expect(useConfigStore.getState().previewContent).toBe('{"key": "value"}');
    });
  });

  describe('reset', () => {
    it('should reset all state to defaults', () => {
      useConfigStore.getState().setFileName('custom');
      useConfigStore.getState().setFormat('yaml');
      useConfigStore.getState().setFields([
        { id: '1', key: 'test', valueType: 'string', value: '' },
      ]);
      useConfigStore.getState().setErrors([
        { fieldId: '1', type: 'error' as const, message: 'Error' },
      ]);
      useConfigStore.getState().setPreviewContent('content');

      useConfigStore.getState().reset();

      const state = useConfigStore.getState();
      expect(state.fileName).toBe('config');
      expect(state.format).toBe('json');
      expect(state.fields).toEqual([]);
      expect(state.errors).toEqual([]);
      expect(state.previewContent).toBe('');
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
            {
              id: '3',
              key: 'level3',
              valueType: 'object',
              value: '',
              children: [
                { id: '4', key: 'deep', valueType: 'string', value: 'value' },
              ],
            },
          ],
        },
      ],
    };
    useConfigStore.getState().setFields([deepField]);
    useConfigStore.getState().updateField('4', { value: 'newValue' });
    
    const fields = useConfigStore.getState().fields;
    expect(fields[0].children?.[0].children?.[0].children?.[0].value).toBe('newValue');
  });

  it('should handle array of arrays', () => {
    const field: ConfigField = {
      id: '1',
      key: 'matrix',
      valueType: 'array',
      value: '',
      arrayItemType: 'array',
      children: [
        {
          id: '2',
          key: '0',
          valueType: 'array',
          value: '',
          arrayItemType: 'number',
          children: [
            { id: '3', key: '0', valueType: 'number', value: 1 },
            { id: '4', key: '1', valueType: 'number', value: 2 },
          ],
        },
      ],
    };
    useConfigStore.getState().setFields([field]);
    expect(useConfigStore.getState().fields[0].children?.[0].children?.length).toBe(2);
  });

  it('should handle mixed types in object', () => {
    const field: ConfigField = {
      id: '1',
      key: 'mixed',
      valueType: 'object',
      value: '',
      children: [
        { id: '2', key: 'str', valueType: 'string', value: 'text' },
        { id: '3', key: 'num', valueType: 'number', value: 42 },
        { id: '4', key: 'bool', valueType: 'boolean', value: true },
        {
          id: '5',
          key: 'arr',
          valueType: 'array',
          value: '',
          children: [],
        },
        {
          id: '6',
          key: 'obj',
          valueType: 'object',
          value: '',
          children: [],
        },
      ],
    };
    useConfigStore.getState().setFields([field]);
    expect(useConfigStore.getState().fields[0].children?.length).toBe(5);
  });

  it('should handle special characters in keys', () => {
    useConfigStore.getState().setFields([
      { id: '1', key: 'key-with-dash', valueType: 'string', value: '' },
      { id: '2', key: 'key.with.dots', valueType: 'string', value: '' },
      { id: '3', key: 'key_with_underscore', valueType: 'string', value: '' },
    ]);
    expect(useConfigStore.getState().fields.length).toBe(3);
  });

  it('should handle empty string values', () => {
    useConfigStore.getState().setFields([
      { id: '1', key: 'empty', valueType: 'string', value: '' },
    ]);
    expect(useConfigStore.getState().fields[0].value).toBe('');
  });

  it('should handle zero and negative numbers', () => {
    useConfigStore.getState().setFields([
      { id: '1', key: 'zero', valueType: 'number', value: 0 },
      { id: '2', key: 'negative', valueType: 'number', value: -42 },
    ]);
    expect(useConfigStore.getState().fields[0].value).toBe(0);
    expect(useConfigStore.getState().fields[1].value).toBe(-42);
  });

  it('should handle float numbers', () => {
    useConfigStore.getState().setFields([
      { id: '1', key: 'float', valueType: 'number', value: 3.14159 },
    ]);
    expect(useConfigStore.getState().fields[0].value).toBe(3.14159);
  });
});

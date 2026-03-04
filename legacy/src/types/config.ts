export type ConfigFormat = 'env' | 'json' | 'yaml' | 'toml';

export type ValueType = 'string' | 'number' | 'boolean' | 'array' | 'object';

export interface ConfigField {
  id: string;
  key: string;
  valueType: ValueType;
  value: string | number | boolean | ConfigField[] | null;
  children?: ConfigField[];
  arrayItemType?: ValueType;
}

export interface ConfigState {
  fileName: string;
  format: ConfigFormat;
  fields: ConfigField[];
}

export interface ValidationError {
  fieldId: string;
  type: 'error' | 'warning';
  message: string;
}

export const FORMAT_SUPPORTED_TYPES: Record<ConfigFormat, ValueType[]> = {
  env: ['string'],
  json: ['string', 'number', 'boolean', 'array', 'object'],
  yaml: ['string', 'number', 'boolean', 'array', 'object'],
  toml: ['string', 'number', 'boolean', 'array', 'object'],
};

export const FORMAT_EXTENSIONS: Record<ConfigFormat, string> = {
  env: '.env',
  json: '.json',
  yaml: '.yaml',
  toml: '.toml',
};

export const FORMAT_LABELS: Record<ConfigFormat, string> = {
  env: 'Environment (.env)',
  json: 'JSON',
  yaml: 'YAML',
  toml: 'TOML',
};

let idCounter = 0;

export const generateId = (): string => {
  idCounter += 1;
  return `field_${Date.now()}_${idCounter}`;
};

export const getFileNameFromPath = (path: string): string => {
  const parts = path.split(/[/\\]/);
  const fileName = parts[parts.length - 1];
  const dotIndex = fileName.lastIndexOf('.');
  return dotIndex > 0 ? fileName.substring(0, dotIndex) : fileName;
};

export const getExtensionFromPath = (path: string): string => {
  const dotIndex = path.lastIndexOf('.');
  return dotIndex > 0 ? path.substring(dotIndex + 1).toLowerCase() : '';
};

export const isValidEnvKey = (key: string): boolean => {
  return /^[A-Z][A-Z0-9_]*$/.test(key);
};

export const isValidKey = (key: string, format: string): { valid: boolean; warning?: string } => {
  if (!key.trim()) {
    return { valid: false };
  }

  if (format === 'env') {
    if (!isValidEnvKey(key)) {
      return {
        valid: true,
        warning: 'ENV keys should be UPPER_SNAKE_CASE (e.g., DATABASE_HOST)',
      };
    }
  }

  if (format === 'json' || format === 'yaml') {
    if (/\s/.test(key)) {
      return {
        valid: true,
        warning: 'Keys with spaces may cause issues in some parsers',
      };
    }
  }

  if (format === 'toml') {
    if (!/^[a-zA-Z_][a-zA-Z0-9_-]*$/.test(key)) {
      return {
        valid: true,
        warning: 'TOML keys should start with a letter or underscore',
      };
    }
  }

  return { valid: true };
};

export const parseValue = (value: string, type: string): string | number | boolean => {
  switch (type) {
    case 'number':
      const num = parseFloat(value);
      return isNaN(num) ? 0 : num;
    case 'boolean':
      return value.toLowerCase() === 'true';
    default:
      return value;
  }
};

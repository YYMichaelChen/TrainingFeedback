import type { ComponentProps } from 'react';

export function Button({ className = '', ...props }: ComponentProps<'button'>) {
  return <button className={`inline-flex items-center justify-center gap-2 control ${className}`} {...props} />;
}

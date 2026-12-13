import { Slot } from '@radix-ui/react-slot';
import type { ComponentProps } from 'react';

export function Button({ asChild, className = '', ...props }: ComponentProps<'button'> & { asChild?: boolean }) {
  const Component = asChild ? Slot : 'button';
  return <Component className={`inline-flex items-center justify-center gap-2 ${className}`} {...props} />;
}

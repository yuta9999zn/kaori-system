import * as React from 'react';
import { Slot } from '@radix-ui/react-slot';
import { cn } from '@/lib/cn';
import { Loader2 } from 'lucide-react';

type Variant = 'default' | 'primary' | 'outline' | 'ghost' | 'destructive';
type Size = 'sm' | 'md' | 'lg';

const variantStyles: Record<Variant, string> = {
  default:     'bg-brand-500 text-white hover:bg-brand-600 disabled:bg-brand-300',
  primary:     'bg-brand-500 text-white hover:bg-brand-600 disabled:bg-brand-300',
  outline:     'bg-transparent border border-subtle text-[#2E2A24] hover:bg-muted',
  ghost:       'bg-transparent text-[#2E2A24] hover:bg-muted',
  destructive: 'bg-danger-500 text-white hover:bg-danger-600',
};
const sizeStyles: Record<Size, string> = {
  sm: 'h-8 px-3 text-small gap-1.5',
  md: 'h-10 px-4 text-body gap-2',
  lg: 'h-12 px-5 text-body gap-2.5',
};

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: Variant;
  size?: Size;
  asChild?: boolean;
  loading?: boolean;
}

export const Button = React.forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant = 'default', size = 'md', asChild = false, loading = false, disabled, children, ...rest }, ref) => {
    const Comp: any = asChild ? Slot : 'button';
    const content = (
      <>
        {loading && <Loader2 className="w-4 h-4 animate-spin" />}
        {children}
      </>
    );
    return (
      <Comp
        ref={ref}
        className={cn(
          'inline-flex items-center justify-center rounded-xl font-medium transition-colors disabled:opacity-60 disabled:cursor-not-allowed',
          variantStyles[variant],
          sizeStyles[size],
          className,
        )}
        disabled={disabled || loading}
        {...rest}
      >
        {asChild ? children : content}
      </Comp>
    );
  },
);
Button.displayName = 'Button';

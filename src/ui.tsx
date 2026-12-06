import { Children, isValidElement, useEffect, useId, useRef, useState, type ComponentPropsWithRef, type SelectHTMLAttributes, type ReactElement } from 'react';
import { createPortal } from 'react-dom';
import { Check, ChevronDown } from 'lucide-react';
import './ui.css';

export function Button({ className = '', ...props }: ComponentPropsWithRef<'button'>) {
  return <button {...props} className={`ui-button ${className}`} />;
}
export function Input({ className = '', ...props }: ComponentPropsWithRef<'input'>) {
  return <input {...props} className={`ui-input ${className}`} />;
}
export function Textarea({ className = '', ...props }: ComponentPropsWithRef<'textarea'>) {
  return <textarea {...props} className={`ui-textarea ${className}`} />;
}

// Retain the native select for form values and React change events; the visible
// popup is shared by every page and rendered outside scrolling panels.
export function Select({ children, className = '', ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
  const native = useRef<HTMLSelectElement>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const popup = useRef<HTMLDivElement>(null);
  const listId = useId();
  const [label, setLabel] = useState(props['aria-label']);
  useEffect(() => {
    const owner = native.current?.closest('label') ?? (props.id ? document.querySelector(`label[for="${props.id}"]`) : null);
    setLabel(props['aria-label'] ?? (owner ? Array.from(owner.childNodes).filter(n => n.nodeType === Node.TEXT_NODE).map(n => n.textContent).join(' ').trim() || owner.querySelector('span')?.textContent?.trim() : undefined));
  }, [props['aria-label'], props.id]);
  const [open, setOpen] = useState(false);
  const [index, setIndex] = useState(0);
  const [position, setPosition] = useState({ top: 0, left: 0, width: 0, maxHeight: 240 });
  const options = Children.toArray(children).flatMap(child => isValidElement(child) && child.type === 'option' ? [child as ReactElement<{value?: string | number; children?: React.ReactNode; disabled?: boolean}>] : []);
  const selected = String(props.value ?? props.defaultValue ?? options[0]?.props.value ?? '');
  function choose(i: number) {
    const option = options[i];
    if (!option || option.props.disabled || !native.current) return;
    native.current.value = String(option.props.value ?? '');
    native.current.dispatchEvent(new Event('change', { bubbles: true }));
    setOpen(false);
    trigger.current?.focus();
  }
  function show() {
    if (props.disabled) return;
    const rect = trigger.current!.getBoundingClientRect();
    const below = window.innerHeight - rect.bottom - 12;
    const height = Math.min(280, Math.max(100, below >= 160 ? below : rect.top - 12));
    setPosition({ left: Math.max(8, Math.min(rect.left, window.innerWidth - rect.width - 8)), top: below >= 160 ? rect.bottom + 5 : Math.max(8, rect.top - height - 5), width: rect.width, maxHeight: height });
    setIndex(Math.max(0, options.findIndex(o => String(o.props.value) === selected)));
    setOpen(true);
  }
  useEffect(() => {
    if (!open) return;
    popup.current?.focus();
    function dismiss(event: Event) { if (!popup.current?.contains(event.target as Node) && !trigger.current?.contains(event.target as Node)) setOpen(false); }
    const close = () => setOpen(false);
    document.addEventListener('pointerdown', dismiss);
    window.addEventListener('resize', close);
    return () => { document.removeEventListener('pointerdown', dismiss); window.removeEventListener('resize', close); };
  }, [open]);
  useEffect(() => { popup.current?.querySelector('[data-highlighted="true"]')?.scrollIntoView({block:'nearest'}); }, [index]);
  return <span className={`ui-select ${className}`}>
    <select {...props} ref={native} tabIndex={-1} aria-hidden="true" className="ui-select-native">{children}</select>
    <button ref={trigger} type="button" className="ui-select-trigger" disabled={props.disabled} aria-haspopup="listbox" aria-controls={open ? listId : undefined} aria-expanded={open} aria-label={label} onClick={() => open ? setOpen(false) : show()} onKeyDown={e => { if (['ArrowDown', 'ArrowUp'].includes(e.key)) { e.preventDefault(); show(); } }}>
      <span>{options.find(o => String(o.props.value) === selected)?.props.children ?? options[0]?.props.children}</span><ChevronDown size={16} aria-hidden="true" />
    </button>
    {open && createPortal(<div id={listId} ref={popup} tabIndex={-1} role="listbox" aria-label={label} aria-activedescendant={`${listId}-${index}`} className="ui-select-menu" style={position} onKeyDown={e => {
      if (e.key === 'Escape' || e.key === 'Tab') { setOpen(false); trigger.current?.focus(); }
      else if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); choose(index); }
      else if (['ArrowDown','ArrowUp','Home','End'].includes(e.key)) { e.preventDefault(); setIndex(e.key === 'Home' ? 0 : e.key === 'End' ? options.length - 1 : (index + (e.key === 'ArrowDown' ? 1 : -1) + options.length) % options.length); }
    }}>{options.map((option, i) => <div key={i} id={`${listId}-${i}`} role="option" aria-selected={String(option.props.value) === selected} aria-disabled={option.props.disabled} data-highlighted={index === i} onPointerMove={() => setIndex(i)} onClick={() => choose(i)}>{option.props.children}{String(option.props.value) === selected && <Check size={15} aria-hidden="true" />}</div>)}</div>, trigger.current?.closest('dialog') ?? document.body)}
  </span>;
}

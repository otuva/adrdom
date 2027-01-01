import { Alert, EmptyState } from '@mantine/core';
import type { ReactNode, Ref } from 'react';
import { Name } from './type';

/** What came of an act, or a fault of the page, over what there is to say of
    it; `head` is where it begins. */
export function Notice({
  head,
  title,
  onClose,
  children,
}: {
  head?: Ref<HTMLSpanElement>;
  title: string;
  onClose?: () => void;
  children?: ReactNode;
}) {
  return (
    <Alert
      variant="default"
      title={
        <span ref={head}>
          <Name>{title}</Name>
        </span>
      }
      withCloseButton={onClose !== undefined}
      closeButtonLabel="Close"
      onClose={onClose}
    >
      {children}
    </Alert>
  );
}

/** What stands where there is nothing to show. */
export function Nothing({ says }: { says: string }) {
  // The tool opens its lines in lower case; alone on a screen it is a sentence.
  return <EmptyState py="lg" title={<Name>{says.charAt(0).toUpperCase() + says.slice(1)}</Name>} />;
}

import { Box, Button, EmptyState, Group, NavLink } from '@mantine/core';
import { useHotkeys } from '@mantine/hooks';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Link, useLocation, useNavigate, useSearchParams } from 'react-router';
import { useAct, type Act as Sent } from './api';
import { Approval, PartLines, PartMark } from './Approval';
import { Status } from './icons';
import { Lines } from './lines';
import { Moved, MOVERS } from './moves';
import { Outcome } from './Outcome';
import { Question } from './Question';
import { addressOf, useRecords, workAddress } from './records';
import type { Question as Asked, Work } from './record';
import { Reading, Shell } from './Shell';
import { Body, Heading, Label, Name, Note } from './type';

function Movers({ children }: { children: ReactNode }) {
  return (
    <Box px="sm" pt="md" pb={4}>
      <Label>{children}</Label>
    </Box>
  );
}

/** Every move under who makes it: the owner's to pick, the others' to read. */
function List({ picked }: { picked?: Work }) {
  const { page, held } = useRecords();
  const { work, findings } = page.waiting;
  const address = (w: Work) => {
    const on = w.question === null ? undefined : held.get(w.question);
    return w.mover === 'owner' ? workAddress(w) : on && addressOf(on);
  };
  return (
    <nav aria-label="Moves">
      {MOVERS.map(([who, label]) => {
        const moves = work.filter((w) => w.mover === who);
        return (
          moves.length > 0 && (
            <div key={who}>
              <Movers>{label}</Movers>
              {moves.map((w) => {
                const to = address(w);
                const move = (
                  <Moved work={w}>
                    <Body>{w.title}</Body>
                    {w.note && <Note>{w.note}</Note>}
                  </Moved>
                );
                return to ? (
                  <NavLink
                    key={w.key}
                    component={Link}
                    to={to}
                    label={move}
                    active={w === picked}
                  />
                ) : (
                  <Box key={w.key} px="sm" py={8}>
                    {move}
                  </Box>
                );
              })}
            </div>
          )
        );
      })}
      {findings.length > 0 && (
        <>
          <Movers>Findings</Movers>
          <Box px="sm" py={4}>
            <Lines rows={findings} />
          </Box>
        </>
      )}
    </nav>
  );
}

type Acts = {
  send: (act: Sent) => void;
  skip: () => void;
  pending: boolean;
  outcome: ReactNode;
  picked: Work;
};

function Frame({
  picked,
  outcome,
  acts,
  children,
}: {
  picked?: Work;
  outcome: ReactNode;
  acts?: ReactNode;
  children: ReactNode;
}) {
  return (
    <Shell
      screen="waiting"
      list={<List picked={picked} />}
      acts={
        acts && (
          <Group h="100%" px="md" gap="sm" justify="flex-end" wrap="nowrap">
            {acts}
          </Group>
        )
      }
    >
      <Reading>
        {outcome}
        {children}
      </Reading>
    </Shell>
  );
}

function Skip({ skip, pending }: Acts) {
  return (
    <Button variant="default" disabled={pending} onClick={skip}>
      Skip
    </Button>
  );
}

function ApproveWork(acts: Acts) {
  const { picked, send, pending, outcome } = acts;
  const { act } = picked;
  if (act.kind !== 'approve' && act.kind !== 'approve_entry') {
    // Nothing the page can offer: the move as the tool prints it.
    return (
      <Frame picked={picked} outcome={outcome} acts={<Skip {...acts} />}>
        <Lines rows={[picked.line]} />
      </Frame>
    );
  }
  return (
    <Frame
      picked={picked}
      outcome={outcome}
      acts={
        <>
          <Skip {...acts} />
          <Button
            loading={pending}
            onClick={() =>
              send({
                path: '/api/approve',
                file: act.file,
                entry: act.kind === 'approve_entry' ? act.name : undefined,
              })
            }
          >
            Approve
          </Button>
        </>
      }
    >
      <div>
        <Group gap="xs">
          <Heading level={1}>{picked.title}</Heading>
          {act.kind === 'approve' && act.status.name !== 'changed' && (
            <Status state={act.status} />
          )}
          {act.kind === 'approve_entry' && act.part && <PartMark part={act.part} />}
        </Group>
        <Note>{act.file}</Note>
      </div>
      {act.kind === 'approve' ? (
        <Approval act={act} />
      ) : (
        act.part && <PartLines part={act.part} />
      )}
    </Frame>
  );
}

/** Whether a key pressed on `target` is the page's to take: a dialog over
    the page and a control that is not the option picked keep their own. */
function taken(target: EventTarget | null) {
  if (!(target instanceof Element)) {
    return false;
  }
  const control = target.closest('button, a');
  return control !== null && control.getAttribute('aria-checked') !== 'true';
}

function inDialog(target: EventTarget | null) {
  return target instanceof Element && target.closest('[role="dialog"]') !== null;
}

function AnswerWork({ question, version, ...acts }: Acts & { question: Asked; version: string }) {
  const { picked, send, skip, pending, outcome } = acts;
  const [letter, setLetter] = useState<string | null>(null);
  const answer = (given: string) =>
    send({ path: '/api/answer', id: question.key, version, answer: given });
  const key = (run: () => void) => (event: KeyboardEvent) => {
    if (!pending && !inDialog(event.target)) {
      run();
    }
  };
  useHotkeys([
    ...question.options.map(
      (o) => [o.letter, key(() => setLetter(o.letter))] as [string, (e: KeyboardEvent) => void],
    ),
    ['s', key(skip)],
    [
      'Enter',
      (event) => {
        if (letter !== null && !taken(event.target)) {
          event.preventDefault();
          key(() => answer(letter))(event);
        }
      },
      { preventDefault: false },
    ],
  ]);
  return (
    <Frame
      picked={picked}
      outcome={outcome}
      acts={
        <>
          <Skip {...acts} />
          <Button variant="default" disabled={pending} onClick={() => answer('refuse')}>
            Refuse
          </Button>
          <Button loading={pending} onClick={() => answer(letter ?? '')}>
            {letter === null ? 'Answer' : `Answer ${letter}`}
          </Button>
        </>
      }
    >
      <Question
        question={question}
        place={picked.place}
        pick={{ letter, onPick: setLetter }}
      />
    </Frame>
  );
}

export function WaitingScreen() {
  const { page, held } = useRecords();
  const act = useAct(page.token);
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const { key: visit } = useLocation();
  const now = useRef(visit);
  useEffect(() => {
    now.current = visit;
  }, [visit]);
  const owed = page.waiting.work.filter((w) => w.mover === 'owner');
  // The address picks the move when the owner goes to it. The record read
  // again never does: the move on the screen stays there while it waits.
  const [shown, setShown] = useState<{ visit?: string; key?: string }>({});
  const of = (key?: string | null) => owed.find((w) => w.key === key);
  const went = visit !== shown.visit;
  const picked = (went ? of(params.get('work')) : undefined) ?? of(shown.key) ?? owed[0];
  const key = picked?.key;
  if (went || key !== shown.key) {
    setShown({ visit, key });
  }
  useEffect(() => {
    window.scrollTo(0, 0);
  }, [key]);

  const outcome = (act.data || act.error) && <Outcome act={act} />;
  if (!picked) {
    return (
      <Frame outcome={outcome}>
        <EmptyState
          title={
            <Name>
              {page.waiting.work.length > 0 ? 'Nothing waits for you' : page.waiting.nothing}
            </Name>
          }
        />
      </Frame>
    );
  }
  const skip = () => navigate(workAddress(owed[(owed.indexOf(picked) + 1) % owed.length]));
  const acts: Acts = {
    picked,
    outcome,
    skip,
    pending: act.isPending,
    // The next one opens, unless the owner went to another meanwhile.
    send: (sent) =>
      act.mutate(sent, { onSuccess: (done) => done.wrote && now.current === visit && skip() }),
  };
  const on = picked.question === null ? undefined : held.get(picked.question);
  if (on?.kind === 'question' && on.question.version !== null) {
    const { question } = on;
    const version = on.question.version;
    return <AnswerWork key={`${question.key}@${version}`} {...acts} question={question} version={version} />;
  }
  return <ApproveWork key={key} {...acts} />;
}

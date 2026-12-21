-- One diagnostic each: a bare instance that names an entity rather than a
-- component (LRM 11.7.1), and a statement label GUARD that clashes with
-- the implicit GUARD of its block (LRM 11.2, 12.3). NVC 1.23.1 and GHDL
-- 6.1.0 report both.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:151..152: error[DT0218]: e denotes entity work.e, not a component or a procedure
-- CHECK-NEXT: t.vhd:308..313: error[DT0216]: guard is already declared in this declarative region
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal s : bit;
begin
  -- A bare instance naming an entity: one diagnostic, not a missing port.
  u1 : work.e;
  -- A statement labelled guard in a guarded block: one diagnostic for the
  -- label, none for the guarded assignment.
  b : block (s = '1')
  begin
    guard : s <= guarded '1';
  end block;
end;

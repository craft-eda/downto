-- A guarded block implicitly declares the signal GUARD (LRM 11.2); a statement
-- label or an explicit declaration named guard in that block is an illegal
-- homograph.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 261..266 guard -> work.e(a).b3.guard@guard
-- CHECK: e.vhd:106..111: error[DT0216]: guard is already declared in this declarative region
-- CHECK: e.vhd:179..184: error[DT0208]: guard is already declared in this declarative region
-- CHECK-NOT: error
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s : bit;
begin
  b1 : block (s = '1')
  begin
    guard : s <= guarded '0';
  end block;
  b2 : block (s = '1')
    signal guard : bit;
  begin
  end block;
  b3 : block (s = '1')
  begin
    s <= guarded guard;
  end block;
end architecture;

-- The GUARD of a guarded assignment is a signal: a generic constant named
-- GUARD, or an alias named GUARD of a constant, is not one (LRM 11.6).
-- NVC 1.23.1 and GHDL 6.1.0 reject both blocks.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:190..207: error[DT0370]: GUARD here is not a signal of type BOOLEAN: a guarded assignment needs the GUARD signal of a guarded block or a BOOLEAN signal named GUARD (LRM 11.6)
-- CHECK-NEXT: t.vhd:353..370: error[DT0370]: GUARD here is not a signal of type BOOLEAN: a guarded assignment needs the GUARD signal of a guarded block or a BOOLEAN signal named GUARD (LRM 11.6)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal s : bit;
begin
  -- A generic constant named GUARD.
  b1 : block
    generic (guard : boolean);
    generic map (guard => true);
  begin
    s <= guarded '1';
  end block;
  -- An alias named GUARD of a constant.
  b2 : block
    constant k : boolean := true;
    alias guard : boolean is k;
  begin
    s <= guarded '1';
  end block;
end;

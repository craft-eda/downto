-- A guarded assignment needs a signal GUARD: the implicit one of a block
-- with a guard condition or an explicit BOOLEAN signal (LRM 11.6). NVC
-- 1.23.1 and GHDL 6.1.0 reject both blocks.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:281..296: error[DT0370]: no signal GUARD is visible: a guarded assignment needs the GUARD signal of a guarded block or a BOOLEAN signal named GUARD (LRM 11.6)
-- CHECK-NEXT: t.vhd:406..421: error[DT0370]: GUARD here is not a signal of type BOOLEAN: a guarded assignment needs the GUARD signal of a guarded block or a BOOLEAN signal named GUARD (LRM 11.6)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function resolve (v : bit_vector) return bit is
  begin
    return v(v'left);
  end function;
  signal s : resolve bit register;
  signal d : bit;
begin
  -- A block without a guard condition declares no GUARD.
  b1 : block is
  begin
    s <= guarded d;
  end block;
  -- An explicit GUARD that is not BOOLEAN.
  b2 : block is
    signal guard : bit;
  begin
    s <= guarded d;
  end block;
end;

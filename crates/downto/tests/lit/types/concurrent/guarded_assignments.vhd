-- Guarded assignments under the GUARD of a guarded block and under an
-- explicit BOOLEAN GUARD, a guarded aggregate target, an unguarded signal
-- as the target of a guarded assignment, and a null element in a process
-- (LRM 11.6, 10.5.2.2). NVC 1.23.1 and GHDL 6.1.0 accept it.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function resolve (v : bit_vector) return bit is
  begin
    return v(v'left);
  end function;
  signal g : resolve bit bus;
  signal h : resolve bit register;
  signal p, q : bit;
  signal d : bit;
begin
  -- The implicit GUARD of a guarded block.
  b1 : block (d = '1') is
  begin
    g <= guarded d;
    (g, h) <= guarded bit_vector'("01");
    p <= guarded d after 1 ns;
    q <= d;
  end block;
  -- An explicit BOOLEAN signal named GUARD.
  b2 : block is
    signal guard : boolean;
  begin
    h <= guarded d;
  end block;
  -- A sequential assignment may give a guarded signal a null element.
  process (d) is
  begin
    g <= null;
  end process;
end;

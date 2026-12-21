-- The rules of the equivalent processes apply to concurrent statements:
-- targets and their modes, actuals of a concurrent procedure call and reads
-- of a linkage port (LRM 11.4, 11.6, 10.5.2.1, 4.2.2.1, 6.5.2); the
-- expression of a case generate statement is discrete or a one-dimensional
-- character array (LRM 11.8). NVC 1.23.1 and GHDL 6.1.0 reject each
-- statement.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:213..222: error[DT0336]: i is a port of mode in: it cannot be updated by a signal assignment (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:225..232: error[DT0335]: c is a constant: the target of a signal assignment must be a signal (LRM 10.5.2.1)
-- CHECK-NEXT: t.vhd:238..245: error[DT0341]: the actual for signal parameter x must be a name of a signal (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:255..256: error[DT0345]: l is a port of mode linkage, which can be read only as the actual for a formal of mode linkage (LRM 6.5.2)
-- CHECK-NEXT: t.vhd:271..272: error[DT0343]: the expression of a case generate statement is of type real: it must be discrete, or a one-dimensional array whose element type is a character type (LRM 11.8)
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (i : in bit; l : linkage bit);
end;
architecture a of e is
  constant c : bit := '0';
  signal s : bit;
  signal r : real;
  procedure ps (signal x : in bit) is
  begin
  end procedure;
begin
  i <= '1';
  c <= s;
  ps(s and s);
  s <= l;
  gen : case r generate
    when others =>
  end generate;
end;

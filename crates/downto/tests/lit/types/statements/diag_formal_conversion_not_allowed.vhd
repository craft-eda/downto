-- A conversion in the formal part of an association, a function call or a
-- type conversion of the formal designator, carries data from the formal
-- to the actual, so it needs a formal of mode out, inout, buffer or
-- linkage and an actual other than open (LRM 6.5.7.1): a parameter of
-- mode in, a constant parameter and a function's parameter have none.
-- GHDL 6.1.0 rejects all five; NVC 1.23.1 supports no conversion in a
-- formal part. stmt_formal_conversions.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:742..749: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:772..779: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:802..809: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:836..843: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:858..865: error[DT0341]: a conversion in the formal part of y needs an actual, not open (LRM 6.5.7.1)
-- CHECK-NOT: error
-- FILE: t.vhd
entity fc is
end entity;
architecture a of fc is
  function to_i(b : bit) return integer is
  begin
    return bit'pos(b);
  end function;
  function to_b(i : integer) return bit is
  begin
    return bit'val(i);
  end function;
  function f(x : bit) return integer is
  begin
    return bit'pos(x);
  end function;
  procedure pin(x : in bit; y : out bit) is
  begin
    y := x;
  end procedure;
  procedure pk(constant x : bit; y : out bit) is
  begin
    y := x;
  end procedure;
  procedure pr(x : in integer; y : out bit) is
  begin
    y := '1';
  end procedure;
  procedure po(y : out bit) is
  begin
    y := '1';
  end procedure;
begin
  process
    variable i : integer;
    variable b : bit;
    variable r : real;
  begin
    pin(to_i(x) => i, y => b);
    pr(real(x) => r, y => b);
    pk(to_i(x) => i, y => b);
    i := f(to_i(x) => i);
    po(to_i(y) => open);
    wait;
  end process;
end architecture;

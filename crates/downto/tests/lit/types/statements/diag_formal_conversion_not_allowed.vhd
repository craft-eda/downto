-- A conversion in the formal part of an association, a function call or a
-- type conversion of the formal designator, carries data from the formal
-- to the actual, so it needs a formal of mode out, inout, buffer or
-- linkage and an actual other than open, and it must lead from the
-- formal's type to the actual's; for a formal of mode inout the actual,
-- after any conversion in its actual part, must be of the formal's type
-- too (LRM 6.5.7.1). A signal or file parameter takes no conversion at all
-- (LRM 4.2.2.3, 4.2.2.4). The rules hold through a selected function name,
-- an alias of a procedure and a procedure instance. GHDL 6.1.0 rejects
-- every call; NVC 1.23.1 supports no conversion in a formal part.
-- stmt_formal_conversions.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:1524..1531: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1554..1561: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1584..1591: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1618..1625: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1640..1647: error[DT0341]: a conversion in the formal part of y needs an actual, not open (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1665..1681: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1704..1711: error[DT0341]: a conversion in the formal part needs a formal of mode out, inout, buffer or linkage, and x is of mode in (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1735..1742: error[DT0341]: x is of mode inout, so its actual must be of its type integer after any conversion in the actual part, not of type real (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1758..1765: error[DT0341]: the conversion in the formal part of x does not take its type integer (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1782..1798: error[DT0341]: the conversion in the formal part of x gives type real, not the actual's type integer (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1815..1822: error[DT0341]: the conversion in the formal part of x gives type real, not the actual's type integer (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1837..1844: error[DT0341]: the conversion in the formal part of x gives type real, not the actual's type integer (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1861..1868: error[DT0341]: the conversion in the formal part of x does not take its type integer (LRM 6.5.7.1)
-- CHECK-NEXT: t.vhd:1883..1890: error[DT0341]: signal parameter x takes no conversion in its formal part (LRM 4.2.2.3)
-- CHECK-NEXT: t.vhd:1906..1911: error[DT0341]: file parameter f takes no conversion in its formal part (LRM 4.2.2.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package cvt is
  function to_r(i : integer) return real;
  procedure pg generic (type t) parameter (x : out t);
end package;
package body cvt is
  function to_r(i : integer) return real is
  begin
    return real(i);
  end function;
  procedure pg generic (type t) parameter (x : out t) is
  begin
  end procedure;
end package body;
entity fc is
end entity;
architecture a of fc is
  type text is file of string;
  function to_i(b : bit) return integer is
  begin
    return bit'pos(b);
  end function;
  function f(x : bit) return integer is
  begin
    return bit'pos(x);
  end function;
  function ft(file f : text) return integer is
  begin
    return 0;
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
  procedure pio(x : inout integer) is
  begin
    x := x + 1;
  end procedure;
  procedure pout(x : out integer) is
  begin
    x := 1;
  end procedure;
  procedure ps(signal x : out integer) is
  begin
    x <= 1;
  end procedure;
  procedure pf(file f : text) is
  begin
  end procedure;
  alias pa is pr [integer, bit];
  procedure pi is new work.cvt.pg generic map (t => integer);
  signal sr : real;
  file tf : text;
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
    pr(work.cvt.to_r(x) => r, y => b);
    pa(real(x) => r, y => b);
    pio(real(x) => r);
    pio(to_i(x) => b);
    pout(work.cvt.to_r(x) => i);
    pout(real(x) => i);
    pi(real(x) => i);
    pout(to_i(x) => i);
    ps(real(x) => sr);
    pf(ft(f) => tf);
    wait;
  end process;
end architecture;

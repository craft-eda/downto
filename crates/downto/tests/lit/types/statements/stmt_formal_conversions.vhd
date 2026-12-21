-- Conversions in the formal part that LRM 6.5.7.1 allows: for formals of
-- mode out and inout whose conversion leads from the formal's type to the
-- actual's, with the inout actual of the formal's type after the
-- conversion in its actual part; through a selected function name, an
-- alias of a procedure and a procedure instance. An element of an array
-- formal named by index is no conversion, and an overloaded procedure one
-- of whose candidates has an out formal of the designator's name, which
-- typing leaves unresolved, is not reported. GHDL 6.1.0 rejects
-- `pio(integer(x) => i)`, an inout conversion with none in its actual
-- part, which no clause requires; NVC 1.23.1 supports no conversion in a
-- formal part.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.cvt package t.vhd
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
  function to_i(b : bit) return integer is
  begin
    return bit'pos(b);
  end function;
  function to_n(r : real) return integer is
  begin
    return integer(r);
  end function;
  procedure pin(x : in bit; y : out bit) is
  begin
    y := x;
  end procedure;
  procedure pio(x : inout integer) is
  begin
    x := x + 1;
  end procedure;
  procedure pout(x : out integer) is
  begin
    x := 1;
  end procedure;
  alias pa is pout [integer];
  procedure pi is new work.cvt.pg generic map (t => integer);
  procedure pv(v : out bit_vector(0 to 1)) is
  begin
    v := "01";
  end procedure;
  procedure q(x : in bit) is
  begin
  end procedure;
  procedure q(x : out bit; z : integer) is
  begin
    x := '0';
  end procedure;
begin
  process
    variable i : integer;
    variable b : bit;
    variable r : real;
  begin
    pin(x => b, to_i(y) => i);
    pio(real(x) => integer(r));
    pio(work.cvt.to_r(x) => to_n(r));
    pio(integer(x) => i);
    pout(work.cvt.to_r(x) => r);
    pa(real(x) => r);
    pi(real(x) => r);
    pv(v(0) => b, v(1) => b);
    q(to_i(x) => i, z => 1);
    wait;
  end process;
end architecture;

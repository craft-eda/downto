-- Conversions in the formal part for formals of mode out and inout, an
-- element of an array formal named by index (no conversion), and an
-- overloaded procedure one of whose candidates has an out formal of the
-- designator's name, which typing leaves unresolved, are not reported
-- (LRM 6.5.7.1). GHDL 6.1.0 rejects the inout conversion that has no
-- conversion in its actual part, which no clause requires; NVC 1.23.1
-- supports no conversion in a formal part.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.fc entity t.vhd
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
  procedure pin(x : in bit; y : out bit) is
  begin
    y := x;
  end procedure;
  procedure pio(x : inout bit) is
  begin
    x := not x;
  end procedure;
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
  begin
    pin(x => b, to_i(y) => i);
    pio(to_i(x) => i);
    pv(v(0) => b, v(1) => b);
    q(to_i(x) => i, z => 1);
    wait;
  end process;
end architecture;

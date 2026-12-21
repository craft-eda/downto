-- Of overloaded procedures, only the one called is a child of the caller
-- (LRM 4.3): a process with a sensitivity list may call the overload that
-- does not wait, whichever of the two is declared first (LRM 11.3). A call
-- of a function with one parameter on a variable name converts the
-- variable for a formal of mode in or inout, and for mode inout the
-- function's parameter and result are of the type of the formal (LRM
-- 6.5.7.1).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
end entity e;

architecture a of e is
  signal s : bit;

  procedure p(x : integer) is
  begin
    wait for 1 ns;
  end procedure;

  procedure p(x : bit) is
  begin
  end procedure;

  procedure q(x : bit) is
  begin
  end procedure;

  procedure q(x : integer) is
  begin
    wait for 1 ns;
  end procedure;

  procedure take(variable x : in integer) is
  begin
  end procedure;

  procedure swap(variable x : inout integer) is
  begin
    x := x + 1;
  end procedure;

  function h(v : real) return integer is
  begin
    return integer(v);
  end function;

  function twice(i : integer) return integer is
  begin
    return 2 * i;
  end function;
begin
  r : process (s) is
    variable f : real := 1.0;
    variable i : integer := 0;
  begin
    p('1');
    q('1');
    take(h(f));
    swap(twice(i));
    swap(integer(i));
  end process r;
end architecture a;

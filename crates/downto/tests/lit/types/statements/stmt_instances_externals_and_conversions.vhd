-- Calls of a package instance's procedures and of a procedure instance
-- that wait, from a process without a sensitivity list, and of one that
-- does not wait from a process with one (LRM 4.3, 4.4, 11.3); a procedure
-- of a process driving an external name (LRM 10.5.2.2); a type conversion
-- of a variable name for a variable formal of mode in (LRM 6.5.7.1); a pure
-- function reading 'EVENT of its own signal parameter and 'LENGTH of an
-- outer signal (LRM 4.3).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (n : natural);
  procedure w;
  procedure tick(variable c : inout natural);
end package gp;

package body gp is
  procedure w is
  begin
    wait for n * 1 ns;
  end procedure;

  procedure tick(variable c : inout natural) is
  begin
    c := c + n;
  end procedure;
end package body gp;

package gp_i is new work.gp generic map (n => 1);

entity e is
end entity e;

architecture a of e is
  signal s : bit;
  signal v : bit_vector(0 to 3);

  procedure gw generic (n : natural) is
  begin
    wait for n * 1 ns;
  end procedure;

  procedure w is new gw generic map (n => 1);

  procedure take(variable x : in integer) is
  begin
  end procedure;

  function edge(signal x : bit) return boolean is
  begin
    return x'event and x = '1';
  end function;

  function width return natural is
  begin
    return v'length;
  end function;
begin
  p : process is
    variable c : natural := 0;
    variable r : real := 1.0;
    procedure poke is
    begin
      << signal .e.s : bit >> <= '1';
    end procedure;
  begin
    work.gp_i.w;
    w;
    poke;
    take(integer(r));
    wait;
  end process p;

  q : process (s) is
    variable c : natural := 0;
  begin
    work.gp_i.tick(c);
  end process q;
end architecture a;

-- A use clause in a process does not hide the architecture's c: the process
-- is within the immediate scope of that homograph (LRM 12.4 a, 12.2).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 154..158 work -> work@library
-- CHECK-NEXT: 159..160 p -> work.p@package
-- CHECK-NEXT: 183..186 bit -> std.standard.bit@type
-- CHECK-NEXT: 190..191 c -> work.e(a).c@constant
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
entity e is
end entity;
architecture a of e is
  constant c : bit := '0';
begin
  process is
    use work.p.all;
    variable v : bit := c;
  begin
    wait;
  end process;
end architecture;

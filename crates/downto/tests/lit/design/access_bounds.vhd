-- In a callee the constraint of an access type can have bounds that are known
-- only when it is called, as those of an array can: they are taken where the
-- subtype or the variable is declared, and are those of the designated subtype
-- (DS-3, DS-10, DS-16, LRM 5.4.1, 14.4.2.4). A call that fixes them has a
-- callee with their values.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(sim)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range 4 downto 0) of type 2
-- CHECK-NEXT: type 4: s = work.top(sim).ptr access type 3
-- CHECK-NEXT: type 5: work.top(sim).ptr access type 3
-- CHECK-NEXT: type 6: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 7: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 0 range s.all'left downto 0) of type 2
-- CHECK-NEXT: type 9: s = work.top(sim).ptr access type 8
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 0 range e.all'left downto 0) of type 2
-- CHECK-NEXT: type 11: work.top(sim).ptr access type 10
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: variable n : type 0 at
-- CHECK-NEXT: call subprogram 0(3)
-- CHECK-NEXT: call subprogram 2(n)
-- CHECK-NEXT: wait
-- CHECK-NEXT: subprogram 0: procedure work.top(sim).pp[std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter k : constant in type 0 = 3 at
-- CHECK-NEXT: variable d : type 4 at
-- CHECK-NEXT: variable e : type 5 at
-- CHECK-NEXT: d.all(0) := '1'
-- CHECK-NEXT: e.all(0) := '1'
-- CHECK-NEXT: subprogram 1: function work.top(sim).above[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: return value (n + 1) : type 7
-- CHECK-NEXT: subprogram 2: procedure work.top(sim).pp[std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter k : constant in type 0 at
-- CHECK-NEXT: bound s.all'left : type 0 = subprogram 1(k) at
-- CHECK-NEXT: variable d : type 9 at
-- CHECK-NEXT: bound e.all'left : type 0 = subprogram 1(k) at
-- CHECK-NEXT: variable e : type 11 at
-- CHECK-NEXT: d.all(0) := '1'
-- CHECK-NEXT: e.all(0) := '1'
-- FILE: t.vhd
entity top is
end entity;
architecture sim of top is
  type ptr is access bit_vector;
  function above(n : natural) return natural is begin return n + 1; end;
  procedure pp(k : natural) is
    subtype s is ptr(above(k) downto 0);
    variable d : s;
    variable e : ptr(above(k) downto 0);
  begin
    d(0) := '1'; e(0) := '1';
  end procedure;
begin
  process
    variable n : natural;
  begin
    pp(3); pp(n);
    wait;
  end process;
end architecture;

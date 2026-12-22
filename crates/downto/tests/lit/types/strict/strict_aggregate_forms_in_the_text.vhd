-- Under --strict, aggregates the text admits report nothing: elements
-- that are string or bit string literals, named elements of the element
-- type, a discrete range choice, a record aggregate of plain values, an
-- aggregate with others in a constant declaration (LRM 9.3.3.3 f) and
-- subaggregates of a multidimensional array with others (LRM 9.3.3.3 k).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.p.ok1 : work.p.mem
-- CHECK-NEXT: constant work.p.ok2 : work.p.mem
-- CHECK-NEXT: constant work.p.ok3 : work.p.pair
-- CHECK-NEXT: constant work.p.ok4 : work.p.grid
-- CHECK-NEXT: constant work.p.ok5 : work.p.grid
-- CHECK-NEXT: constant work.p.ok6 : std.standard.bit_vector(0 to 3)
-- CHECK-NEXT: constant work.p.ok7 : work.p.mem
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (0 to 1) of bit_vector(0 to 3);
  type grid is array (0 to 1, 0 to 1) of bit;
  type pair is record
    a : integer;
    b : bit_vector(0 to 1);
  end record;
  constant ok1 : mem := (0 => x"1", 1 => x"2");
  constant ok2 : mem := (x"1", x"2");
  constant ok3 : pair := (a => 1, b => "10");
  constant ok4 : grid := (others => (others => '0'));
  constant ok5 : grid := ("01", (others => '1'));
  constant ok6 : bit_vector(0 to 3) := (others => '0');
  constant ok7 : mem := (0 to 1 => x"3");
end;

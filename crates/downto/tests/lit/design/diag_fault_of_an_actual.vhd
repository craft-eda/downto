-- What an instance is not given cites the error in what its actual names: the
-- slice of an alias, an external name, written there or behind an alias, a
-- range and a function without a body. The error in the map of `own` is no
-- reason for the subtype that its other actual, an expression of signals,
-- does not give (DS-12, LRM 6.5.7.1, 6.6.2, 8.7).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the subtype of port d: error, DT0406 at t.vhd:{{[0-9.]+}}: slice 7 downto 1 is outside the index range 3 downto 0 (in instance :top)
-- CHECK-NEXT: port d : in unknown 0, unresolved at
-- CHECK-NEXT: port e : in type 0, unresolved = '0' at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved = '0' at
-- CHECK: unit 2: work.leaf(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the subtype of port d: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: port d : in unknown 0, unresolved at
-- CHECK-NEXT: port e : in type 0, unresolved = '0' at
-- CHECK: unit 3: work.valued(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch1 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK: unit 4: work.valued(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch5 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK: unit 5: work.valued(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0220 at t.vhd:{{[0-9.]+}}: function no_body has no body
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK: unit 6: work.leaf(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the subtype of port d: error, DT0406 at t.vhd:{{[0-9.]+}}: slice 7 downto 1 is outside the index range 3 downto 0 (in instance :top)
-- CHECK-NEXT: port d : in unknown 0, unresolved at
-- CHECK-NEXT: port e : in type 0, unresolved = '0' at
-- CHECK: unit 7: work.leaf(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the subtype of port d: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port d is not evaluated (object) (in work.leaf(a))
-- CHECK-NEXT: port d : in unknown 0, unresolved at
-- CHECK-NEXT: port e : in type 0, unresolved = '0' at
-- CHECK: unit 8: work.top(a)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: unknown 0: the actual of port d of instance sliced: error, DT0406 at t.vhd:{{[0-9.]+}}: slice 7 downto 1 is outside the index range 3 downto 0 (in instance :top)
-- CHECK-NEXT: unknown 1: the actual of port e of instance external: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch3 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: unknown 2: the actual of port e of instance aliased: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch2 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: unknown 3: the actual of port d of instance ranged: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 4: the actual of port d of instance negated: error, DT0406 at t.vhd:{{[0-9.]+}}: slice 7 downto 1 is outside the index range 3 downto 0 (in instance :top)
-- CHECK-NEXT: unknown 5: the actual of port d of instance own: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port d of instance own is an expression of signals, which is not lowered (in work.top(a))
-- CHECK-NEXT: unknown 6: the actual of port e of instance own: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch6 is not declared
-- CHECK-NEXT: signal v : type 2, unresolved at
-- CHECK-NEXT: instance sliced in block 0: unit 0 at
-- CHECK-NEXT: port 0 => unknown 0
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance external in block 0: unit 1 at
-- CHECK-NEXT: port 0 => v
-- CHECK-NEXT: port 1 => unknown 1
-- CHECK-NEXT: instance aliased in block 0: unit 1 at
-- CHECK-NEXT: port 0 => v
-- CHECK-NEXT: port 1 => unknown 2
-- CHECK-NEXT: instance ranged in block 0: unit 2 at
-- CHECK-NEXT: port 0 => unknown 3
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance aliased_value in block 0: unit 3 at
-- CHECK-NEXT: instance external_value in block 0: unit 4 at
-- CHECK-NEXT: instance called in block 0: unit 5 at
-- CHECK-NEXT: instance negated in block 0: unit 6 at
-- CHECK-NEXT: port 0 => unknown 4
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance own in block 0: unit 7 at
-- CHECK-NEXT: port 0 => unknown 5
-- CHECK-NEXT: port 1 => unknown 6
-- FILE: t.vhd
entity leaf is
  port (d : in bit_vector; e : in bit := '0');
end entity;
architecture a of leaf is
begin
end architecture;
entity valued is
  generic (n : integer := 1);
end entity;
architecture a of valued is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  function no_body return integer;
  signal v : bit_vector(3 downto 0);
  alias slice is v(7 downto 1);
  alias number is << constant .top.nosuch1 : integer >>;
  alias wire is << signal .top.nosuch2 : bit >>;
begin
  sliced : entity work.leaf port map (d => slice);
  external : entity work.leaf port map (d => v, e => << signal .top.nosuch3 : bit >>);
  aliased : entity work.leaf port map (d => v, e => wire);
  ranged : entity work.leaf port map (d => v(nosuch4'range));
  aliased_value : entity work.valued generic map (n => number);
  external_value : entity work.valued generic map (n => << constant .top.nosuch5 : integer >>);
  called : entity work.valued generic map (n => no_body);
  negated : entity work.leaf port map (d => not slice);
  own : entity work.leaf port map (d => not v, e => nosuch6);
end architecture;

-- The reason that a unit lacks a generic lies in what instantiates it: the
-- unknowns of the unit, also two levels down, cite that error (DS-12, LRM
-- 6.5.7.2).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the value of generic w: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 1: the subtype of port d: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: unknown 2: the subtype of signal s: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: generic w : type 0 = unknown 0 at
-- CHECK-NEXT: generic t : type is type 1 at
-- CHECK-NEXT: port d : in unknown 1, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved at
-- CHECK-NEXT: signal s : unknown 2, unresolved at
-- CHECK: unit 1: work.mid(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0206 at t.vhd:{{[0-9.]+}}: missing is not declared
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK-NEXT: signal d : type 3, unresolved at
-- CHECK-NEXT: signal e : type 2, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => e
-- CHECK: unit 2: work.leaf(rtl)
-- CHECK: type 0: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 4 to 9) of type 2
-- CHECK-NEXT: unknown 0: what generic type t denotes: error, DT0350 at t.vhd:{{[0-9.]+}}: the actual of a generic type must denote a type or subtype, and d does not (LRM 6.5.7.2)
-- CHECK-NEXT: unknown 1: the subtype of port e: error, DT0350 at t.vhd:{{[0-9.]+}}: the actual of a generic type must denote a type or subtype, and d does not (LRM 6.5.7.2)
-- CHECK-NEXT: generic w : type 0 = 4 at
-- CHECK-NEXT: generic t : type is unknown 0 at
-- CHECK-NEXT: port d : in type 3, unresolved at
-- CHECK-NEXT: port e : in unknown 1, resolution unknown 1 at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK: unit 3: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: unknown 0: the actual of port e of instance b: error, DT0350 at t.vhd:{{[0-9.]+}}: the actual of a generic type must denote a type or subtype, and d does not (LRM 6.5.7.2)
-- CHECK-NEXT: signal d : type 2, unresolved at
-- CHECK-NEXT: signal e : type 1, unresolved at
-- CHECK-NEXT: instance a in block 0: unit 1 at
-- CHECK-NEXT: instance b in block 0: unit 2 at
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: port 1 => unknown 0
-- FILE: t.vhd
entity leaf is
  generic (
    w : positive;
    type t);
  port (
    d : in bit_vector(w - 1 downto 0);
    e : in t);
end entity;
architecture rtl of leaf is
  signal s : bit_vector(w to 9);
begin
end architecture;
entity mid is
  generic (
    n : positive);
end entity;
architecture rtl of mid is
  signal d : bit_vector(3 downto 0);
  signal e : bit;
begin
  u : entity work.leaf generic map (w => n + 1, t => bit) port map (d => d, e => e);
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal d : bit_vector(3 downto 0);
  signal e : bit;
begin
  a : entity work.mid generic map (n => missing);
  b : entity work.leaf generic map (w => 4, t => d) port map (d => d, e => e);
end architecture;

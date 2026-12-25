-- An alias of an object in a port map is what it names, viewed with the index
-- ranges of the alias (DS-6, LRM 6.6.2). The subtype of a port with an open
-- index range that only an alias of a library package gives is not evaluated.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 0 to 7) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK: unit 2: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 2 to 3) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK: unit 3: work.leaf(rtl)
-- CHECK: unknown 0: the subtype of port d: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port d is not evaluated (object) (in work.leaf(rtl))
-- CHECK-NEXT: port d : in unknown 0, unresolved at
-- CHECK: unit 4: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 1 to 4) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK: unit 5: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range 0 to 7) of type 1
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 0 range 2 to 5) of type 1
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 0 range 1 to 4) of type 1
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 0 range 2 to 3) of type 1
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 0 range 15 downto 0) of type 1
-- CHECK-NEXT: signal s : type 2, unresolved at
-- CHECK-NEXT: global 0 work.p.wide : type 7, unresolved at
-- CHECK-NEXT: global 1 work.p.fixed : type 5 = "0110" (1 to 4) at
-- CHECK-NEXT: instance a in block 0: unit 0 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: instance b in block 0: unit 1 at
-- CHECK-NEXT: port 0 => s as type 3
-- CHECK-NEXT: instance c in block 0: unit 2 at
-- CHECK-NEXT: port 0 => s as type 3(2 to 5) as type 5(2 to 3)
-- CHECK-NEXT: instance e in block 0: unit 3 at
-- CHECK-NEXT: port 0 => global 0(7 downto 0)
-- CHECK-NEXT: instance f in block 0: unit 4 at
-- CHECK-NEXT: port 0 => global 1
-- FILE: t.vhd
package p is
  signal wide : bit_vector(15 downto 0);
  constant fixed : bit_vector(1 to 4) := "0110";
  alias low : bit_vector(7 downto 0) is wide(7 downto 0);
end package;
entity leaf is
  port (
    d : in bit_vector);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal s : bit_vector(7 downto 0);
  alias same : bit_vector(7 downto 0) is s;
  alias flipped : bit_vector(0 to 7) is s;
  alias part : bit_vector(1 to 4) is flipped(2 to 5);
begin
  a : entity work.leaf port map (d => same);
  b : entity work.leaf port map (d => flipped);
  c : entity work.leaf port map (d => part(2 to 3));
  e : entity work.leaf port map (d => work.p.low);
  f : entity work.leaf port map (d => work.p.fixed);
end architecture;

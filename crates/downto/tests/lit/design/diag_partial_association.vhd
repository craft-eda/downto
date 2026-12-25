-- A port associated by its parts or through a conversion, an expression of
-- signals and an expression of a binding indication are not lowered: each is
-- unknown, with a warning at its place (DS-12, LRM 6.5.7.1, 7.3.2.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 3: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port d : in type 2, unresolved at
-- CHECK-NEXT: port e : in type 1, unresolved at
-- CHECK-NEXT: port q : out type 3, unresolved at
-- CHECK: unit 1: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: real = std.standard.real range -1.7976931348623157e308 to 1.7976931348623157e308
-- CHECK-NEXT: type 2: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the actual of port d of instance a: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port d of instance a is not lowered where the parts of the port or a conversion of it are associated (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the actual of port e of instance a: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port e of instance a is an expression of signals, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the actual of port q of instance a: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port q of instance a is not lowered where the parts of the port or a conversion of it are associated (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the actual of port d of instance c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port d of instance c is an expression of a binding indication, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: signal x : type 0, unresolved at
-- CHECK-NEXT: signal y : type 0, unresolved at
-- CHECK-NEXT: signal r : type 1, unresolved at
-- CHECK-NEXT: signal n : type 2, unresolved at
-- CHECK-NEXT: instance a in block 0: unit 0 at
-- CHECK-NEXT: port 0 => unknown 0
-- CHECK-NEXT: port 1 => unknown 1
-- CHECK-NEXT: port 2 => unknown 2
-- CHECK-NEXT: instance c in block 0: unit 0 [component work.top(rtl).box] at
-- CHECK-NEXT: port 0 => unknown 3
-- CHECK-NEXT: port 1 => x
-- CHECK-NEXT: port 2 => n
-- FILE: t.vhd
entity leaf is
  port (
    d : in bit_vector(1 downto 0);
    e : in bit;
    q : out integer);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  function to_bits (n : integer) return bit is
  begin
    return '0';
  end function;
  component box is
    port (
      e : in bit;
      q : out integer);
  end component;
  for c : box use entity work.leaf(rtl) port map (d => "01", e => e, q => q);
  signal x, y : bit;
  signal r : real;
  signal n : integer;
begin
  a : entity work.leaf port map (d(0) => x, d(1) => y, e => x and y, real(q) => r);
  c : box port map (e => x, q => n);
end architecture;

-- An instance of a component is bound by default, by a configuration
-- specification to a design entity or a configuration, or to nothing by
-- `open` (DS-6, LRM 7.3.2, 7.3.3). Its associations follow the ports of the
-- entity: a port of the component that is left open gives its default (LRM
-- 6.5.7.1).
-- RUN: downto design --top work.top --arch=last t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.inv(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port b : out type 0, unresolved at
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK: unit 1: work.slow(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : out type 0, unresolved at
-- CHECK: unit 2: work.slow(gates)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : out type 0, unresolved at
-- CHECK: unit 3: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: signal x : type 0, unresolved at
-- CHECK-NEXT: signal y : type 0, unresolved at
-- CHECK-NEXT: signal z : type 0, unresolved at
-- CHECK-NEXT: instance plain in block 0: unit 0 [component work.top(rtl).inv] at
-- CHECK-NEXT: port 0 => y
-- CHECK-NEXT: port 1 => x
-- CHECK-NEXT: instance swapped in block 0: unit 1 [component work.top(rtl).inv] at
-- CHECK-NEXT: port 0 => x
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: instance chosen in block 0: unit 2 [component work.top(rtl).inv] [configuration work.slow_gates] at
-- CHECK-NEXT: port 0 => '1'
-- CHECK-NEXT: port 1 => z
-- CHECK-NEXT: instance nothing in block 0: black box work.top(rtl).inv at
-- CHECK-NEXT: port a : in type 0 = '1'
-- CHECK-NEXT: port b : out type 0
-- CHECK-NEXT: port 0 => x
-- CHECK-NEXT: port 1 => open
-- FILE: t.vhd
entity slow is
  port (
    a : in bit;
    b : out bit);
end entity;
architecture rtl of slow is
begin
end architecture;
architecture gates of slow is
begin
end architecture;
entity inv is
  port (
    b : out bit;
    a : in bit);
end entity;
architecture rtl of inv is
begin
end architecture;
configuration slow_gates of slow is
  for gates
  end for;
end configuration;
entity top is
end entity;
architecture rtl of top is
  component inv is
    port (
      a : in bit := '1';
      b : out bit);
  end component;
  signal x, y, z : bit;
  for swapped : inv use entity work.slow(rtl) port map (a => a, b => b);
  for chosen : inv use configuration work.slow_gates;
  for nothing : inv use open;
begin
  plain : inv port map (a => x, b => y);
  swapped : inv port map (x, open);
  chosen : inv port map (b => z);
  nothing : inv port map (a => x);
end architecture;

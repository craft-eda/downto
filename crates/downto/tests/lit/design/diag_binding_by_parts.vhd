-- A binding indication that associates a port or generic of the entity by its
-- parts or through a conversion does associate it: it is not open, and what
-- depends on its value or index ranges is unknown and gives no error (LRM
-- 6.5.6.3, 6.5.7.1, 7.3.2.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the value of generic g: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic g is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: unknown 1: the subtype of port i: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port i is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: unknown 2: the subtype of port o: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of port o is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: generic g : type 2 = unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port i : in unknown 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: port o : out unknown 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: unknown 0: the actual of port i of instance x: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port i of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the actual of port j of instance x: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port j of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the actual of port o of instance x: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the actual of port o of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK: instance x in block 0: unit 0 [component work.top(rtl).comp] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => unknown 0
-- CHECK-NEXT: port 1 => unknown 1
-- CHECK-NEXT: port 2 => unknown 2
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value of generic g is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of port i is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of port o is not evaluated (unsupported) (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the actual of port i of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the actual of port j of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the actual of port o of instance x is not lowered where a binding associates parts of the port or a conversion of it (in work.top(rtl))
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type nibble is array (3 downto 0) of bit;
end package;
use work.p.all;
entity leaf is
  generic (g : bit_vector(1 downto 0));
  port (i : in bit_vector; j : in bit_vector(1 downto 0); o : out bit_vector);
end entity;
architecture rtl of leaf is begin end architecture;
use work.p.all;
entity top is
end entity;
architecture rtl of top is
  component comp is
    generic (h, l : bit := '1');
    port (a, b : in bit; q : out nibble);
  end component;
  for x : comp use entity work.leaf(rtl)
    generic map (g(1) => h, g(0) => l)
    port map (i(1) => a, i(0) => b, j(1) => a, j(0) => b, nibble(o) => q);
  signal a, b : bit;
  signal n : nibble;
begin
  x : comp port map (a => a, b => b, q => n);
end architecture;

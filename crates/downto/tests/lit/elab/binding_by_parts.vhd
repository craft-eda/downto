-- A binding indication that associates a port or generic of the entity by its
-- parts or through a conversion does associate it: it is not open, and what
-- depends on its value or index ranges is unknown and gives no error (LRM
-- 6.5.6.3, 6.5.7.1, 7.3.2.1).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: x: work.leaf(rtl) [component comp]
-- CHECK-NEXT: generic g : ?
-- CHECK-NEXT: port i : in ?
-- CHECK-NEXT: port j : in bit_vector(1 downto 0)
-- CHECK-NEXT: port o : out ?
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

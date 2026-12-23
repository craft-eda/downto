-- A component instance bound by default associates each local generic and
-- port with the entity's formal of the same name (LRM 7.3.3): the local
-- generic's value, or its default when the instance leaves it open, and
-- the entity's default for a formal the component lacks.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal r : bit
-- CHECK-NEXT:   direct: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic tag : integer = 0
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   defaulted: work.leaf(a) [component leaf]
-- CHECK-NEXT:     generic w : positive = 3
-- CHECK-NEXT:     generic tag : integer = 0
-- CHECK-NEXT:     port d : in bit_vector(2 downto 0)
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   none: unbound [component other]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (w : positive := 2; tag : integer := 0);
  port (d : in bit_vector(w - 1 downto 0); q : out bit);
end entity;
architecture a of leaf is
begin
end architecture;
package comps is
  component leaf is
    generic (w : positive := 3);
    port (d : in bit_vector(w - 1 downto 0); q : out bit);
  end component;
end package;
use work.comps.all;
entity top is
end entity;
architecture rtl of top is
  component other is
    port (q : out bit);
  end component;
  signal s : bit_vector(3 downto 0);
  signal r : bit;
begin
  direct : component leaf generic map (w => 4) port map (d => s, q => r);
  defaulted : leaf port map (d => s(2 downto 0), q => open);
  none : other port map (q => open);
end architecture;

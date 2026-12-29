-- Through a component, each local port is the actual of the entity's port
-- of its name (LRM 7.3.3): a local port left open takes the index ranges
-- of the instance's actual, whether an alias, a slice, an inertial
-- expression or a conversion to a constrained subtype (LRM 5.3.2.2,
-- 6.5.6.3), and the entity's port keeps its own constrained ranges.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal k : integer
-- CHECK-NEXT:   by_alias: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(7 downto 0)
-- CHECK-NEXT:     port n : in natural
-- CHECK-NEXT:   by_slice: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(1 downto 0)
-- CHECK-NEXT:     port n : in natural
-- CHECK-NEXT:   by_inertial: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port n : in natural
-- CHECK-NEXT:   by_conversion: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     port e : in bit_vector(0 downto 0)
-- CHECK-NEXT:     port n : in natural
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit_vector(3 downto 0); e : in bit_vector; n : in natural);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit_vector; e : in bit_vector; n : in natural);
  end component;
  signal s : bit_vector(7 downto 0);
  subtype nibble is bit_vector(3 downto 0);
  alias low : bit_vector(3 downto 0) is s(3 downto 0);
  signal k : integer;
  function to_nat(b : bit_vector) return natural is
  begin
    return 0;
  end function;
begin
  by_alias : leaf port map (d => low, e => s, n => 1);
  by_slice : leaf port map (d => s(7 downto 4), e => s(1 downto 0), n => 3);
  by_inertial : leaf port map (d => inertial not low, e => low, n => to_nat(s));
  by_conversion : leaf port map (d => nibble(low), e => s(0 downto 0), n => natural(k));
end architecture;

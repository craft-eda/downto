-- An external name may stand wherever a name of its class may: in an
-- alias declaration, also of a part of the object or as the name another
-- alias renames (LRM 6.6.2); in the default expression of a generic,
-- evaluated in the instance that takes the default (LRM 6.5.6.2); in a
-- port map, whose actual it is (LRM 6.5.7.1); in a function called while
-- a constant is elaborated (LRM 14.2); and in a recursive entity, where a
-- relative pathname in a generate statement reaches the instance holding
-- it, at every depth. An external name may also
-- denote an alias of an object (via_alias); its object is the alias.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant unit : natural = 2
-- CHECK-NEXT:   constant weight : natural = 10
-- CHECK-NEXT:   constant four : natural = 4
-- CHECK-NEXT:   constant six : natural = 6
-- CHECK-NEXT:   external constant .top.unit : natural -> :top:unit
-- CHECK-NEXT:   external constant .top.unit : natural -> :top:unit
-- CHECK-NEXT:   external signal .top.s.line : bit_vector(3 downto 0) -> :top:s:line
-- CHECK-NEXT:   s: work.src(a)
-- CHECK-NEXT:     generic k : natural = 3
-- CHECK-NEXT:     signal line : bit_vector(3 downto 0)
-- CHECK-NEXT:     external constant ^.unit : natural -> :top:unit
-- CHECK-NEXT:   n: work.node(rec)
-- CHECK-NEXT:     generic depth : natural = 2
-- CHECK-NEXT:     generic scale : natural = 2
-- CHECK-NEXT:     generic base : natural = 0
-- CHECK-NEXT:     port i : in bit
-- CHECK-NEXT:     constant weight : natural = 2
-- CHECK-NEXT:     external constant .top.unit : natural -> :top:unit
-- CHECK-NEXT:     more: if generate, alternative 1
-- CHECK-NEXT:       constant up : natural = 2
-- CHECK-NEXT:       external constant ^.weight : natural -> :top:n:weight
-- CHECK-NEXT:       sub: work.node(rec)
-- CHECK-NEXT:         generic depth : natural = 1
-- CHECK-NEXT:         generic scale : natural = 2
-- CHECK-NEXT:         generic base : natural = 2
-- CHECK-NEXT:         port i : in bit
-- CHECK-NEXT:         constant weight : natural = 4
-- CHECK-NEXT:         external constant .top.unit : natural -> :top:unit
-- CHECK-NEXT:         more: if generate, alternative 1
-- CHECK-NEXT:           constant up : natural = 4
-- CHECK-NEXT:           external constant ^.weight : natural -> :top:n:more:sub:weight
-- CHECK-NEXT:           sub: work.node(rec)
-- CHECK-NEXT:             generic depth : natural = 0
-- CHECK-NEXT:             generic scale : natural = 2
-- CHECK-NEXT:             generic base : natural = 4
-- CHECK-NEXT:             port i : in bit
-- CHECK-NEXT:             constant weight : natural = 6
-- CHECK-NEXT:             external constant .top.unit : natural -> :top:unit
-- CHECK-NEXT:             more: if generate, no block
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant from_deep : natural = 6
-- CHECK-NEXT:     constant from_alias : natural = 10
-- CHECK-NEXT:     external signal .top.s.line : bit_vector(3 downto 0) -> :top:s:line
-- CHECK-NEXT:     external signal .top.s.low : bit_vector(1 downto 0) -> :top:s:low
-- CHECK-NEXT:     external constant .top.n.more.sub.more.sub.weight : natural -> :top:n:more:sub:more:sub:weight
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity node is
  generic (
    depth : natural;
    scale : natural := << constant .top.unit : natural >>;
    base : natural := 0
  );
  port (i : in bit);
end entity;
architecture rec of node is
  constant weight : natural := base + scale;
begin
  more : if depth > 0 generate
    constant up : natural := << constant ^.weight : natural >>;
  begin
    sub : entity work.node generic map (depth => depth - 1, base => up) port map (i => i);
  end generate;
end architecture;
entity src is
  generic (k : natural := << constant ^.unit : natural >> + 1);
end entity;
architecture a of src is
  signal line : bit_vector(3 downto 0);
  alias low is line(1 downto 0);
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  constant unit : natural := 2;
  constant weight : natural := 10;
  function twice_unit return natural is
  begin
    return 2 * << constant .top.unit : natural >>;
  end function;
  constant four : natural := twice_unit;
  alias u is << constant .top.unit : natural >>;
  alias u_again is u;
  constant six : natural := u + u_again + 2;
begin
  s : entity work.src;
  n : entity work.node
    generic map (depth => 2)
    port map (i => << signal .top.s.line : bit_vector(3 downto 0) >>(3));
  b : block
    alias top_bit is << signal .top.s.line : bit_vector(3 downto 0) >>(3);
    alias via_alias is << signal .top.s.low : bit_vector(1 downto 0) >>;
    constant from_deep : natural := << constant .top.n.more.sub.more.sub.weight : natural >>;
    constant from_alias : natural := u * 5;
  begin
  end block;
end architecture;

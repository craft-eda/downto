-- The block configuration of an if or case generate statement applies to
-- the block of the alternative its alternative label names; one without a
-- generate specification, to the block of the first condition of an if
-- generate statement (LRM 3.4.2). A block not generated takes none: the
-- else block of c3 keeps the default binding.
-- RUN: downto elab --top work.cfg t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   generic n : natural = 2
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   c0: if generate, alternative 1
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:   c1: if generate, alternative rest
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:   c2: case generate, alternative two
-- CHECK-NEXT:     u: work.leaf(b) [component leaf]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:   c3: if generate, alternative 2
-- CHECK-NEXT:     v: work.single(x) [component single]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (d : in bit);
end entity;
architecture a of leaf is
begin
end architecture;
architecture b of leaf is
begin
end architecture;
entity single is
end entity;
architecture x of single is
begin
end architecture;
entity top is
  generic (n : natural := 2);
end entity;
architecture rtl of top is
  component leaf is
    port (d : in bit);
  end component;
  component single is
  end component;
  signal s : bit;
begin
  c0 : if n > 1 generate
    u : leaf port map (d => s);
  end generate;
  c1 : if small: n < 2 generate
    u : leaf port map (d => s);
  elsif large: n > 5 generate
    u : leaf port map (d => s);
  else rest: generate
    u : leaf port map (d => s);
  end generate;
  c2 : case n generate
    when one: 1 =>
      u : leaf port map (d => s);
    when two: 2 =>
      u : leaf port map (d => s);
    when others =>
      u : leaf port map (d => s);
  end generate;
  c3 : if n > 5 generate
    v : single;
  else generate
    v : single;
  end generate;
end architecture;
configuration cfg of top is
  for rtl
    for c0
      for u : leaf use entity work.leaf(b); end for;
    end for;
    for c1(small)
      for u : leaf use entity work.leaf(a); end for;
    end for;
    for c1(rest)
      for u : leaf use entity work.leaf(b); end for;
    end for;
    for c2(one)
      for u : leaf use entity work.leaf(a); end for;
    end for;
    for c2(two)
      for u : leaf use entity work.leaf(b); end for;
    end for;
    for c3
      for v : single use open; end for;
    end for;
  end for;
end configuration;

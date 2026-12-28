-- An aggregate with others associated with a part of a formal needs a member of
-- a fully constrained array subtype, by the constraint of the member or of the
-- formal around it, or a slice (LRM 9.3.3.3 a). For a formal of a generic type
-- the subtype that the actual denotes decides (6.5.3).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9.]+}}: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- FILE: t.vhd
package p is
  type rec is record a : bit_vector(1 downto 0); b : bit_vector; end record;
  type open_words is array (natural range <>) of bit_vector;
end package;
use work.p.all;
entity leaf is
  generic (g : open_words(0 to 1)(3 downto 0); h : open_words(0 to 1)(open));
  port (r : in rec; s : in rec(b(1 downto 0)); o : in bit_vector; w : in open_words);
end entity;
architecture rtl of leaf is begin end architecture;
entity gen is
  generic (type t; c : t);
  port (x : in t);
end entity;
architecture rtl of gen is begin end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  parts : entity work.leaf
    generic map (
      g(0) => (others => '1'),
      g(1)(3 downto 2) => (others => '1'), g(1)(1 downto 0) => (others => '0'),
      h(0) => (others => '1'),
      h(1)(0 to 1) => (others => '1'))
    port map (
      r.a => (others => '0'), r.b => (others => '1'),
      s.a => (others => '0'), s.b => (others => '1'),
      o(0 to 3) => (others => '0'),
      w(0) => ((others => '0')), w(1)(0 to 3) => (others => '0'));
  closed : entity work.gen
    generic map (t => bit_vector(3 downto 0), c => (others => '0'))
    port map (x => (others => '1'));
  unconstrained : entity work.gen
    generic map (t => bit_vector, c => (others => '0'))
    port map (x => (others => '1'));
end architecture;

-- The hierarchy under a root design entity (LRM 14.2): each direct entity
-- instantiation is the block of its design entity (11.7.3, 14.5.4), with
-- the generics in the order of the generic clause, each from its actual or
-- its default (14.3.3.1), a subtype that names earlier generics (14.3.2),
-- the index ranges of an unconstrained port from its actual, a slice
-- keeping the actual's own ranges (5.3.2.2 e 3), and the entity's
-- declarations before the architecture's (11.7.3, 14.4.1). The two mid
-- instances are equal, positional and named maps alike, and each has its
-- own path. Each process shows its implicit label (19.4.2.3), its
-- sensitivity (11.6) and the longest static prefixes it drives (14.7.2).
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   generic width : positive = 8
-- CHECK-NEXT:   signal clk : bit
-- CHECK-NEXT:   signal a : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal b : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal e : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal c : bit_vector(3 downto 0)
-- CHECK-NEXT:   m0: work.mid(rtl)
-- CHECK-NEXT:     generic n : positive = 8
-- CHECK-NEXT:     port clk : in bit
-- CHECK-NEXT:     port d : in bit_vector(7 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(7 downto 0)
-- CHECK-NEXT:     u: work.leaf(rtl)
-- CHECK-NEXT:       generic w : positive = 8
-- CHECK-NEXT:       generic mode : mode_t = fast
-- CHECK-NEXT:       generic init : bit_vector(7 downto 0) = "00000000" (7 downto 0)
-- CHECK-NEXT:       port clk : in bit
-- CHECK-NEXT:       port d : in bit_vector(7 downto 0)
-- CHECK-NEXT:       port q : out bit_vector(7 downto 0)
-- CHECK-NEXT:       constant twice : natural = 16
-- CHECK-NEXT:       signal mem : mem_t
-- CHECK-NEXT:       signal r : bit_vector(7 downto 0)
-- CHECK-NEXT:       constant last : natural = 7
-- CHECK-NEXT:       _p0: assignment
-- CHECK-NEXT:         sensitivity r
-- CHECK-NEXT:         drives q
-- CHECK-NEXT:   m1: work.mid(rtl)
-- CHECK-NEXT:     generic n : positive = 8
-- CHECK-NEXT:     port clk : in bit
-- CHECK-NEXT:     port d : in bit_vector(7 downto 0)
-- CHECK-NEXT:     port q : out bit_vector(7 downto 0)
-- CHECK-NEXT:     u: work.leaf(rtl)
-- CHECK-NEXT:       generic w : positive = 8
-- CHECK-NEXT:       generic mode : mode_t = fast
-- CHECK-NEXT:       generic init : bit_vector(7 downto 0) = "00000000" (7 downto 0)
-- CHECK-NEXT:       port clk : in bit
-- CHECK-NEXT:       port d : in bit_vector(7 downto 0)
-- CHECK-NEXT:       port q : out bit_vector(7 downto 0)
-- CHECK-NEXT:       constant twice : natural = 16
-- CHECK-NEXT:       signal mem : mem_t
-- CHECK-NEXT:       signal r : bit_vector(7 downto 0)
-- CHECK-NEXT:       constant last : natural = 7
-- CHECK-NEXT:       _p0: assignment
-- CHECK-NEXT:         sensitivity r
-- CHECK-NEXT:         drives q
-- CHECK-NEXT:   l0: work.leaf(rtl)
-- CHECK-NEXT:     generic w : positive = 4
-- CHECK-NEXT:     generic mode : mode_t = idle
-- CHECK-NEXT:     generic init : bit_vector(3 downto 0) = "1010" (3 downto 0)
-- CHECK-NEXT:     port clk : in bit
-- CHECK-NEXT:     port d : in bit_vector(5 downto 2)
-- CHECK-NEXT:     port q : out bit_vector(3 downto 0)
-- CHECK-NEXT:     constant twice : natural = 8
-- CHECK-NEXT:     signal mem : mem_t
-- CHECK-NEXT:     signal r : bit_vector(3 downto 0)
-- CHECK-NEXT:     constant last : natural = 3
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity r
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   _p0: assignment
-- CHECK-NEXT:     sensitivity clk
-- CHECK-NEXT:     drives clk
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package defs is
  type mode_t is (idle, fast, slow);
  constant base : natural := 4;
end package;
use work.defs.all;
entity leaf is
  generic (
    w    : positive := base;
    mode : mode_t := idle;
    init : bit_vector(w - 1 downto 0) := (others => '0'));
  port (
    clk : in bit;
    d   : in bit_vector;
    q   : out bit_vector(w - 1 downto 0));
  constant twice : natural := 2 * w;
end entity;
architecture rtl of leaf is
  type mem_t is array (0 to w - 1) of bit_vector(twice - 1 downto 0);
  signal mem : mem_t;
  signal r : bit_vector(w - 1 downto 0) := init;
  constant last : natural := d'length - 1;
begin
  q <= r;
end architecture;
use work.defs.all;
entity mid is
  generic (n : positive);
  port (clk : in bit; d : in bit_vector(n - 1 downto 0); q : out bit_vector(n - 1 downto 0));
end entity;
architecture rtl of mid is
begin
  u : entity work.leaf(rtl)
    generic map (w => n, mode => fast)
    port map (clk => clk, d => d, q => q);
end architecture;
use work.defs.all;
entity top is
  generic (width : positive := 8);
end entity;
architecture rtl of top is
  signal clk : bit;
  signal a, b, e : bit_vector(width - 1 downto 0);
  signal c : bit_vector(3 downto 0);
begin
  m0 : entity work.mid generic map (n => width) port map (clk, a, b);
  m1 : entity work.mid generic map (n => width) port map (clk => clk, d => a, q => e);
  l0 : entity work.leaf generic map (w => 4, init => "1010") port map (clk => clk, d => a(5 downto 2), q => c);
  clk <= not clk after 5 ns;
end architecture;

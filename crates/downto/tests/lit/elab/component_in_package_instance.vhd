-- A component declared in a generic package has the generics and ports each
-- instance of the package gives it (LRM 4.9, 11.7.2): of q with w = 3, m = gf(3) = 9 and
-- x is 7 bits, and of work.gi with w = 4, m = 12 and x is 9 bits; an actual
-- of its generic map takes the place of a default. So has one seen through a
-- generic package, through an instance declared in another, or in each block
-- of a generate statement, and one of a generic package declared in the
-- architecture.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   signal s : bit_vector(6 downto 0)
-- CHECK-NEXT:   signal t : bit_vector(8 downto 0)
-- CHECK-NEXT:   signal b : bit
-- CHECK-NEXT:   u1: work.cm(a) [component cm]
-- CHECK-NEXT:     generic n : natural = 3
-- CHECK-NEXT:     generic m : natural = 9
-- CHECK-NEXT:     port x : in bit_vector(6 downto 0)
-- CHECK-NEXT:     port y : in bit
-- CHECK-NEXT:     port z : out bit_vector(12 downto 1)
-- CHECK-NEXT:     signal i : bit_vector(6 downto 0)
-- CHECK-NEXT:   u2: work.cm(a) [component cm]
-- CHECK-NEXT:     generic n : natural = 4
-- CHECK-NEXT:     generic m : natural = 12
-- CHECK-NEXT:     port x : in bit_vector(8 downto 0)
-- CHECK-NEXT:     port y : in bit
-- CHECK-NEXT:     port z : out bit_vector(16 downto 1)
-- CHECK-NEXT:     signal i : bit_vector(8 downto 0)
-- CHECK-NEXT:   u3: work.cm(a) [component cm]
-- CHECK-NEXT:     generic n : natural = 3
-- CHECK-NEXT:     generic m : natural = 1
-- CHECK-NEXT:     port x : in bit_vector(6 downto 0)
-- CHECK-NEXT:     port y : in bit
-- CHECK-NEXT:     port z : out bit_vector(4 downto 1)
-- CHECK-NEXT:     signal i : bit_vector(6 downto 0)
-- CHECK-NEXT:   u4: work.lc(a) [component lc]
-- CHECK-NEXT:     generic n : natural = 4
-- CHECK-NEXT:     port x : in bit_vector(4 downto 3)
-- CHECK-NEXT:   u5: work.cm(a) [component cm]
-- CHECK-NEXT:     generic n : natural = 3
-- CHECK-NEXT:     generic m : natural = 9
-- CHECK-NEXT:     port x : in bit_vector(6 downto 0)
-- CHECK-NEXT:     port y : in bit
-- CHECK-NEXT:     port z : out bit_vector(12 downto 1)
-- CHECK-NEXT:     signal i : bit_vector(6 downto 0)
-- CHECK-NEXT:   u6: work.sub(a)
-- CHECK-NEXT:     generic gp : ?
-- CHECK-NEXT:     signal s : bit_vector(6 downto 0)
-- CHECK-NEXT:     signal e : rec
-- CHECK-NEXT:     u: work.cm(a) [component cm]
-- CHECK-NEXT:       generic n : natural = 3
-- CHECK-NEXT:       generic m : natural = 9
-- CHECK-NEXT:       port x : in bit_vector(6 downto 0)
-- CHECK-NEXT:       port y : in bit
-- CHECK-NEXT:       port z : out bit_vector(12 downto 1)
-- CHECK-NEXT:       signal i : bit_vector(6 downto 0)
-- CHECK-NEXT:   ge(1): for generate
-- CHECK-NEXT:     constant j : integer = 1
-- CHECK-NEXT:     signal s : bit_vector(2 downto 0)
-- CHECK-NEXT:     u: work.cm(a) [component cm]
-- CHECK-NEXT:       generic n : natural = 1
-- CHECK-NEXT:       generic m : natural = 3
-- CHECK-NEXT:       port x : in bit_vector(2 downto 0)
-- CHECK-NEXT:       port y : in bit
-- CHECK-NEXT:       port z : out bit_vector(4 downto 1)
-- CHECK-NEXT:       signal i : bit_vector(2 downto 0)
-- CHECK-NEXT:   ge(2): for generate
-- CHECK-NEXT:     constant j : integer = 2
-- CHECK-NEXT:     signal s : bit_vector(4 downto 0)
-- CHECK-NEXT:     u: work.cm(a) [component cm]
-- CHECK-NEXT:       generic n : natural = 2
-- CHECK-NEXT:       generic m : natural = 6
-- CHECK-NEXT:       port x : in bit_vector(4 downto 0)
-- CHECK-NEXT:       port y : in bit
-- CHECK-NEXT:       port z : out bit_vector(8 downto 1)
-- CHECK-NEXT:       signal i : bit_vector(4 downto 0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural; type el);
  constant k : natural := w * 2;
  type rec is record
    a : bit_vector(k downto 0);
    b : el;
  end record;
  function gf(x : natural) return natural;
  component cm is
    generic (n : natural := w; m : natural := gf(n));
    port (x : in bit_vector(k downto 0); y : in el; z : out bit_vector(m + n downto 1));
  end component;
end package;
package body g is
  function gf(x : natural) return natural is
  begin
    return x + k;
  end function;
end package body;
package gi is new work.g generic map (w => 4, el => bit);
entity cm is
  generic (n : natural := 1; m : natural := 1);
  port (x : in bit_vector; y : in bit; z : out bit_vector);
end entity;
architecture a of cm is
  signal i : bit_vector(x'range);
begin
end architecture;
entity lc is
  generic (n : natural := 1);
  port (x : in bit_vector);
end entity;
architecture a of lc is
begin
end architecture;
entity sub is
  generic (package gp is new work.g generic map (<>));
end entity;
architecture a of sub is
  signal s : bit_vector(gp.k downto 0);
  signal e : gp.rec;
begin
  u : component gp.cm port map (x => s, y => e.b, z => open);
end architecture;
entity top is
  generic (n : natural := 3);
end entity;
architecture a of top is
  package lg is
    generic (z : natural);
    constant k : natural := z + 1;
    component lc is
      generic (n : natural := k);
      port (x : in bit_vector(n downto z));
    end component;
    package inn is new work.g generic map (w => z, el => bit);
  end package;
  package q is new work.g generic map (w => n, el => bit);
  package lq is new lg generic map (z => n);
  signal s : bit_vector(q.k downto 0);
  signal t : bit_vector(work.gi.k downto 0);
  signal b : bit;
begin
  u1 : component q.cm port map (x => s, y => b, z => open);
  u2 : component work.gi.cm port map (x => t, y => b, z => open);
  u3 : component q.cm generic map (m => 1) port map (x => s, y => b, z => open);
  u4 : component lq.lc port map (x => "00");
  u5 : component lq.inn.cm port map (x => s, y => b, z => open);
  u6 : entity work.sub generic map (gp => q);
  ge : for j in 1 to 2 generate
    package gq is new work.g generic map (w => j, el => bit);
    signal s : bit_vector(gq.k downto 0);
  begin
    u : component gq.cm port map (x => s, y => b, z => open);
  end generate;
end architecture;

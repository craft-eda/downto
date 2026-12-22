-- The actual of a generic type is resolved as the subtype it denotes in the
-- block that holds the map (LRM 6.5.3, 6.4.2.3), whatever its form: a type
-- mark with an index constraint written as indexing, a subtype indication
-- with an element resolution, a generic type of the enclosing instance at
-- any depth, a subtype declared from one, and a subtype declared in an
-- instance of a generic package. Two drivers of q are an error in ua, uc,
-- ob.n.l, ob.n.k and ig, whose actuals are not resolved, and no error in
-- ud, ue, uf and ih, whose actuals are. The ports show their subtypes.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal a : bit_vector(1 downto 0)
-- CHECK-NEXT:   signal az : bit_vector(1 downto 0)
-- CHECK-NEXT:   signal b : bit
-- CHECK-NEXT:   signal bz : bit
-- CHECK-NEXT:   signal c : std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:   signal cz : std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:   signal d : std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:   signal dz : std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:   signal f : std_logic
-- CHECK-NEXT:   signal fz : std_logic
-- CHECK-NEXT:   signal g : bit
-- CHECK-NEXT:   signal gz : bit
-- CHECK-NEXT:   signal h : std_logic
-- CHECK-NEXT:   signal hz : std_logic
-- CHECK-NEXT:   signal p : std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:   signal pz : std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:   ua: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out bit_vector(1 downto 0)
-- CHECK-NEXT:     port z : in bit_vector(1 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   uc: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:     port z : in std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   ud: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:     port z : in std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   ue: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:     port z : in std_ulogic_vector(1 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   ob: work.outer(a)
-- CHECK-NEXT:     generic o : ?
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     port z : in bit
-- CHECK-NEXT:     n: work.mid(a)
-- CHECK-NEXT:       generic m : ?
-- CHECK-NEXT:       port q : out bit
-- CHECK-NEXT:       port z : in bit
-- CHECK-NEXT:       signal x : w
-- CHECK-NEXT:       signal xz : w
-- CHECK-NEXT:       l: work.leaf(a)
-- CHECK-NEXT:         generic t : ?
-- CHECK-NEXT:         port q : out bit
-- CHECK-NEXT:         port z : in bit
-- CHECK-NEXT:         _p0: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:         _p1: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:       k: work.leaf(a)
-- CHECK-NEXT:         generic t : ?
-- CHECK-NEXT:         port q : out w
-- CHECK-NEXT:         port z : in w
-- CHECK-NEXT:         _p0: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:         _p1: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:   uf: work.outer(a)
-- CHECK-NEXT:     generic o : ?
-- CHECK-NEXT:     port q : out std_logic
-- CHECK-NEXT:     port z : in std_logic
-- CHECK-NEXT:     n: work.mid(a)
-- CHECK-NEXT:       generic m : ?
-- CHECK-NEXT:       port q : out std_logic
-- CHECK-NEXT:       port z : in std_logic
-- CHECK-NEXT:       signal x : w
-- CHECK-NEXT:       signal xz : w
-- CHECK-NEXT:       l: work.leaf(a)
-- CHECK-NEXT:         generic t : ?
-- CHECK-NEXT:         port q : out std_logic
-- CHECK-NEXT:         port z : in std_logic
-- CHECK-NEXT:         _p0: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:         _p1: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:       k: work.leaf(a)
-- CHECK-NEXT:         generic t : ?
-- CHECK-NEXT:         port q : out w
-- CHECK-NEXT:         port z : in w
-- CHECK-NEXT:         _p0: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:         _p1: assignment
-- CHECK-NEXT:           sensitivity z
-- CHECK-NEXT:           drives q
-- CHECK-NEXT:   ig: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out w
-- CHECK-NEXT:     port z : in w
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   ih: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out w
-- CHECK-NEXT:     port z : in w
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT: t.vhd:265..266: error[DT0458]: port q is not resolved and has 2 sources: process _p0 and process _p1 (LRM 6.4.2.3) (in instance :top:ig)
-- CHECK-NEXT: t.vhd:325..332: note: a source
-- CHECK-NEXT: t.vhd:335..342: note: a source
-- CHECK-NEXT: t.vhd:265..266: error[DT0458]: port q is not resolved and has 2 sources: process _p0 and process _p1 (LRM 6.4.2.3) (in instance :top:ob:n:k)
-- CHECK-NEXT: t.vhd:325..332: note: a source
-- CHECK-NEXT: t.vhd:335..342: note: a source
-- CHECK-NEXT: t.vhd:265..266: error[DT0458]: port q is not resolved and has 2 sources: process _p0 and process _p1 (LRM 6.4.2.3) (in instance :top:ob:n:l)
-- CHECK-NEXT: t.vhd:325..332: note: a source
-- CHECK-NEXT: t.vhd:335..342: note: a source
-- CHECK-NEXT: t.vhd:265..266: error[DT0458]: port q is not resolved and has 2 sources: process _p0 and process _p1 (LRM 6.4.2.3) (in instance :top:ua)
-- CHECK-NEXT: t.vhd:325..332: note: a source
-- CHECK-NEXT: t.vhd:335..342: note: a source
-- CHECK-NEXT: t.vhd:265..266: error[DT0458]: port q is not resolved and has 2 sources: process _p0 and process _p1 (LRM 6.4.2.3) (in instance :top:uc)
-- CHECK-NEXT: t.vhd:325..332: note: a source
-- CHECK-NEXT: t.vhd:335..342: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type e);
  subtype w is e;
end package;
package ip is new work.gp generic map (e => bit);
library ieee;
use ieee.std_logic_1164.all;
package lp is new work.gp generic map (e => std_logic);
entity leaf is
  generic (type t);
  port (q : out t; z : in t);
end entity;
architecture a of leaf is
begin
  q <= z;
  q <= z;
end architecture;
entity mid is
  generic (type m);
  port (q : out m; z : in m);
end entity;
architecture a of mid is
  subtype w is m;
  signal x, xz : w;
begin
  l : entity work.leaf generic map (t => m) port map (q => q, z => z);
  k : entity work.leaf generic map (t => w) port map (q => x, z => xz);
end architecture;
entity outer is
  generic (type o);
  port (q : out o; z : in o);
end entity;
architecture a of outer is
begin
  n : entity work.mid generic map (m => o) port map (q => q, z => z);
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
end entity;
architecture rtl of top is
  signal a, az : bit_vector(1 downto 0);
  signal b, bz : bit;
  signal c, cz : std_ulogic_vector(1 downto 0);
  signal d, dz : std_logic_vector(1 downto 0);
  signal f, fz : std_logic;
  signal g, gz : bit;
  signal h, hz : std_logic;
  signal p, pz : std_logic_vector(1 downto 0);
begin
  ua : entity work.leaf generic map (t => bit_vector(1 downto 0)) port map (q => a, z => az);
  uc : entity work.leaf generic map (t => std_ulogic_vector(1 downto 0)) port map (q => c, z => cz);
  ud : entity work.leaf generic map (t => std_logic_vector(1 downto 0)) port map (q => d, z => dz);
  ue : entity work.leaf generic map (t => (resolved) std_ulogic_vector(1 downto 0)) port map (q => p, z => pz);
  ob : entity work.outer generic map (o => bit) port map (q => b, z => bz);
  uf : entity work.outer generic map (o => std_logic) port map (q => f, z => fz);
  ig : entity work.leaf generic map (t => work.ip.w) port map (q => g, z => gz);
  ih : entity work.leaf generic map (t => work.lp.w) port map (q => h, z => hz);
end architecture;

-- Only a resolved signal may have more than one source (LRM 6.4.2.3): a
-- signal of a resolved subtype, or a composite one where each scalar
-- subelement with two sources is resolved, so the resolved field of a
-- record or an array of a resolved element subtype may have several. Two
-- processes that drive disjoint parts of one signal are one source each
-- of different scalars. The out port of an unbound component instance is
-- a source, here the only one of its actual, and an out port left open is
-- none; a block port is a source of its actual in the enclosing block,
-- and a process inside drives the port. A port associated with a longer
-- actual is a source of the elements it matches from the left only
-- (6.5.7.1), so a process may drive the rest. A port of a generic type
-- is resolved as the subtype of its actual (6.5.3).
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   port o : out bit
-- CHECK-NEXT:   signal halves : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal bus_line : wired
-- CHECK-NEXT:   signal lanes : wired_vector(0 to 1)
-- CHECK-NEXT:   signal m : mixed
-- CHECK-NEXT:   signal kept : bit
-- CHECK-NEXT:   signal shared_out : bit
-- CHECK-NEXT:   signal t3 : bit_vector(2 downto 0)
-- CHECK-NEXT:   free: unbound [component missing]
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     port bo : out bit
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives bo
-- CHECK-NEXT:   u: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   p: work.pair(a)
-- CHECK-NEXT:     port q : out bit_vector(1 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   g: work.typed(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out wired
-- CHECK-NEXT:     port z : in wired
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   gen(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     halves_again: if generate, no block
-- CHECK-NEXT:   gen(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     halves_again: if generate, no block
-- CHECK-NEXT:   _p0: assignment
-- CHECK-NEXT:     drives halves(7 downto 4)
-- CHECK-NEXT:   _p1: assignment
-- CHECK-NEXT:     drives halves(3 downto 0)
-- CHECK-NEXT:   _p2: assignment
-- CHECK-NEXT:     drives bus_line
-- CHECK-NEXT:   _p3: assignment
-- CHECK-NEXT:     drives bus_line
-- CHECK-NEXT:   _p4: assignment
-- CHECK-NEXT:     drives lanes(0)
-- CHECK-NEXT:   _p5: assignment
-- CHECK-NEXT:     drives lanes
-- CHECK-NEXT:   _p6: assignment
-- CHECK-NEXT:     drives m.joint
-- CHECK-NEXT:   _p7: assignment
-- CHECK-NEXT:     drives m.joint
-- CHECK-NEXT:   _p8: assignment
-- CHECK-NEXT:     drives m.own
-- CHECK-NEXT:   _p9: assignment
-- CHECK-NEXT:     sensitivity kept
-- CHECK-NEXT:     drives o
-- CHECK-NEXT:   _p10: assignment
-- CHECK-NEXT:     drives t3(0)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package res is
  type bits is array (natural range <>) of bit;
  function any (b : bits) return bit;
  subtype wired is any bit;
  type wired_vector is array (natural range <>) of wired;
  type mixed is record
    joint : wired;
    own : bit;
  end record;
end package;
package body res is
  function any (b : bits) return bit is
  begin
    for i in b'range loop
      if b(i) = '1' then
        return '1';
      end if;
    end loop;
    return '0';
  end function;
end package body;
entity leaf is
  port (q : out bit);
end entity;
architecture a of leaf is
begin
  q <= '1';
end architecture;
entity typed is
  generic (type t);
  port (q : out t; z : in t);
end entity;
architecture a of typed is
begin
  q <= z;
  q <= z;
end architecture;
entity pair is
  port (q : out bit_vector(1 downto 0));
end entity;
architecture a of pair is
begin
  q <= "10";
end architecture;
use work.res.all;
entity top is
  port (o : out bit);
end entity;
architecture rtl of top is
  component leaf is
    port (q : out bit);
  end component;
  component missing is
    port (q : out bit);
  end component;
  signal halves : bit_vector(7 downto 0);
  signal bus_line : wired;
  signal lanes : wired_vector(0 to 1);
  signal m : mixed;
  signal kept, shared_out : bit;
  signal t3 : bit_vector(2 downto 0);
begin
  halves(7 downto 4) <= "0000";
  halves(3 downto 0) <= "1111";
  bus_line <= '1';
  bus_line <= '0';
  lanes(0) <= '1';
  lanes <= "00";
  m.joint <= '1';
  m.joint <= '0';
  m.own <= '1';
  free : component missing port map (q => kept);
  o <= kept;
  b : block is
    port (bo : out bit);
    port map (bo => shared_out);
  begin
    bo <= '0';
  end block;
  u : component leaf port map (q => open);
  p : entity work.pair port map (q => t3);
  g : entity work.typed generic map (t => wired) port map (q => bus_line, z => '0');
  t3(0) <= '1';
  gen : for i in 0 to 1 generate
    halves_again : if i = 5 generate
      kept <= '0';
    end generate;
  end generate;
end architecture;

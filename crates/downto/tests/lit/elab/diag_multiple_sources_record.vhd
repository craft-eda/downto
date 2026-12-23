-- The report names the scalars that two sources share and that are not
-- resolved (LRM 6.4.2.3): in a record whose elements a and b are resolved
-- and c is not, r.c, which pa and pc drive past pb's r.b, and w.c, though
-- both drivers of w drive all of it. A formal converted as a whole is
-- named without an association. The processes of the blocks of a
-- generate statement share one note, with their count.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal r : rec
-- CHECK-NEXT:   signal w : rec
-- CHECK-NEXT:   signal i : integer
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: work.wide(a)
-- CHECK-NEXT:     port q : out bit_vector(1 downto 0)
-- CHECK-NEXT:   u2: work.wide(a)
-- CHECK-NEXT:     port q : out bit_vector(1 downto 0)
-- CHECK-NEXT:   g(0): for generate
-- CHECK-NEXT:     constant k : integer = 0
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives s
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant k : integer = 1
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives s
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant k : integer = 2
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives s
-- CHECK-NEXT:   g(3): for generate
-- CHECK-NEXT:     constant k : integer = 3
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives s
-- CHECK-NEXT:   pa: process
-- CHECK-NEXT:     drives r
-- CHECK-NEXT:   pb: process
-- CHECK-NEXT:     drives r.b
-- CHECK-NEXT:   pc: process
-- CHECK-NEXT:     drives r.c
-- CHECK-NEXT:   _p3: assignment
-- CHECK-NEXT:     drives w
-- CHECK-NEXT:   _p4: assignment
-- CHECK-NEXT:     drives w
-- CHECK-NEXT:   _p5: assignment
-- CHECK-NEXT:     drives s
-- CHECK-NEXT: t.vhd:566..569: error[DT0458]: signal r.c is not resolved and has 2 sources: process pa and process pc (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:619..693: note: a source
-- CHECK-NEXT: t.vhd:763..827: note: a source
-- CHECK-NEXT: t.vhd:566..569: error[DT0458]: signal w.c is not resolved and has 2 sources: process _p3 and process _p4 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:830..851: note: a source
-- CHECK-NEXT: t.vhd:854..875: note: a source
-- CHECK-NEXT: t.vhd:584..591: error[DT0458]: signal i is not resolved and has 2 sources: port q of instance u1 and port q of instance u2 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:923..924: note: a source
-- CHECK-NEXT: t.vhd:974..975: note: a source
-- CHECK-NEXT: t.vhd:606..609: error[DT0458]: signal s is not resolved and has 5 sources: process g(0):_p0, process g(1):_p0, process g(2):_p0, process g(3):_p0 and 1 more (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:1013..1022: note: 4 sources
-- CHECK-NEXT: t.vhd:1041..1050: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package pk is
  type rec is record
    a, b : std_logic;
    c : bit;
  end record;
  function to_int (v : bit_vector) return integer;
end package;
package body pk is
  function to_int (v : bit_vector) return integer is
  begin
    return 0;
  end function;
end package body;
entity wide is
  port (q : out bit_vector(1 downto 0));
end entity;
architecture a of wide is
begin
end architecture;
library ieee;
use ieee.std_logic_1164.all;
use work.pk.all;
entity top is
end entity;
architecture rtl of top is
  signal r, w : rec;
  signal i : integer;
  signal s : bit;
begin
  pa : process is
  begin
    r <= ('0', '0', '0');
    wait;
  end process;
  pb : process is
  begin
    r.b <= '1';
    wait;
  end process;
  pc : process is
  begin
    r.c <= '1';
    wait;
  end process;
  w <= ('0', '0', '0');
  w <= ('1', '1', '1');
  u1 : entity work.wide port map (to_int(q) => i);
  u2 : entity work.wide port map (to_int(q) => i);
  g : for k in 0 to 3 generate
    s <= '1';
  end generate;
  s <= '0';
end architecture;

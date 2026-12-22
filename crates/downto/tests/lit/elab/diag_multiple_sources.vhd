-- A signal that is not resolved has at most one source, else DT0458 (LRM
-- 6.4.2.3). Sources are the drivers of processes and equivalent
-- statements (14.7.2), a procedure called with a signal actual of an out
-- formal among them, and the ports of mode out, inout, buffer or linkage
-- of instances and blocks. The error is reported once per signal at its
-- declaration, naming the first scalars that two sources share, how many
-- sources they have and which, each noted where it is; the resolved field
-- of a record does not resolve its other fields.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal twice : bit
-- CHECK-NEXT:   signal overlap : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal m : mixed
-- CHECK-NEXT:   signal wide : bit_vector(3 downto 0)
-- CHECK-NEXT:   signal from_block : bit
-- CHECK-NEXT:   signal per_block : bit_vector(1 downto 0)
-- CHECK-NEXT:   signal through_call : bit
-- CHECK-NEXT:   u: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port q : out bit_vector(1 downto 0)
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     port bo : out bit
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives bo
-- CHECK-NEXT:   gen(0): for generate
-- CHECK-NEXT:     constant i : integer = 0
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives per_block(0)
-- CHECK-NEXT:   gen(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       drives per_block(0)
-- CHECK-NEXT:   _p0: assignment
-- CHECK-NEXT:     drives twice
-- CHECK-NEXT:   writer: process
-- CHECK-NEXT:     drives twice
-- CHECK-NEXT:   _p2: assignment
-- CHECK-NEXT:     drives overlap(7 downto 3)
-- CHECK-NEXT:   _p3: assignment
-- CHECK-NEXT:     drives overlap(4 downto 0)
-- CHECK-NEXT:   _p4: assignment
-- CHECK-NEXT:     drives m.own
-- CHECK-NEXT:   _p5: assignment
-- CHECK-NEXT:     drives m
-- CHECK-NEXT:   _p6: assignment
-- CHECK-NEXT:     drives wide(1)
-- CHECK-NEXT:   _p7: assignment
-- CHECK-NEXT:     drives from_block
-- CHECK-NEXT:   _p8: call
-- CHECK-NEXT:     drives through_call
-- CHECK-NEXT:   _p9: assignment
-- CHECK-NEXT:     drives through_call
-- CHECK-NEXT: t.vhd:636..639: error[DT0458]: signal twice is not resolved and has 2 sources: process _p0 and process writer (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:932..945: note: a source
-- CHECK-NEXT: t.vhd:948..1018: note: a source
-- CHECK-NEXT: t.vhd:660..682: error[DT0458]: signal overlap(4 downto 3) is not resolved and has 2 sources: process _p2 and process _p3 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:1021..1052: note: a source
-- CHECK-NEXT: t.vhd:1055..1086: note: a source
-- CHECK-NEXT: t.vhd:697..702: error[DT0458]: signal m.own is not resolved and has 2 sources: process _p5 and process _p4 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:1105..1121: note: a source
-- CHECK-NEXT: t.vhd:1089..1102: note: a source
-- CHECK-NEXT: t.vhd:720..742: error[DT0458]: signal wide(1) is not resolved and has 2 sources: port q of instance u and process _p6 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:1158..1174: note: a source
-- CHECK-NEXT: t.vhd:1179..1194: note: a source
-- CHECK-NEXT: t.vhd:766..769: error[DT0458]: signal from_block is not resolved and has 2 sources: port bo of block b and process _p7 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:1255..1265: note: a source
-- CHECK-NEXT: t.vhd:1306..1324: note: a source
-- CHECK-NEXT: t.vhd:792..814: error[DT0458]: signal per_block(0) is not resolved and has 2 sources: process gen(0):_p0 and process gen(1):_p0 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:1362..1382: note: a source
-- CHECK-NEXT: t.vhd:1362..1382: note: a source
-- CHECK-NEXT: t.vhd:840..843: error[DT0458]: signal through_call is not resolved and has 2 sources: process _p8 and process _p9 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:1401..1419: note: a source
-- CHECK-NEXT: t.vhd:1422..1442: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package res is
  type bits is array (natural range <>) of bit;
  function any (b : bits) return bit;
  subtype wired is any bit;
  type mixed is record
    joint : wired;
    own : bit;
  end record;
end package;
package body res is
  function any (b : bits) return bit is
  begin
    return b(b'left);
  end function;
end package body;
entity leaf is
  port (q : out bit_vector(1 downto 0));
end entity;
architecture a of leaf is
begin
  q <= "00";
end architecture;
use work.res.all;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    port (q : out bit_vector(1 downto 0));
  end component;
  signal twice : bit;
  signal overlap : bit_vector(7 downto 0);
  signal m : mixed;
  signal wide : bit_vector(3 downto 0);
  signal from_block : bit;
  signal per_block : bit_vector(1 downto 0);
  signal through_call : bit;
  procedure set (signal s : out bit) is
  begin
    s <= '1';
  end procedure;
begin
  twice <= '1';
  writer : process is
  begin
    twice <= '0';
    wait;
  end process;
  overlap(7 downto 3) <= "00000";
  overlap(4 downto 0) <= "11111";
  m.own <= '1';
  m <= ('0', '0');
  u : component leaf port map (q => wide(2 downto 1));
  wide(1) <= '1';
  b : block is
    port (bo : out bit);
    port map (bo => from_block);
  begin
    bo <= '0';
  end block;
  from_block <= '1';
  gen : for i in 0 to 1 generate
    per_block(0) <= '1';
  end generate;
  set(through_call);
  through_call <= '0';
end architecture;

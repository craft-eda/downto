-- A signal or port of a generic type is of the subtype the actual of the
-- generic type denotes (LRM 6.5.3), and is resolved as that subtype is: a
-- port and a signal of the type with two drivers each are DT0458 in the
-- instances whose actual is not resolved, a direct one or one through the
-- locals of a component (11.7.2), and legal where the actual is a resolved
-- subtype or names a resolution function.
-- RUN: not downto elab --top work.cfg t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   signal d : bit
-- CHECK-NEXT:   signal w : wired
-- CHECK-NEXT:   plain: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     port z : in bit
-- CHECK-NEXT:     signal inner : bit
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p2: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT:     _p3: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT:   resolved: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out wired
-- CHECK-NEXT:     port z : in wired
-- CHECK-NEXT:     signal inner : wired
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p2: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT:     _p3: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT:   named: work.leaf(a)
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     port z : in bit
-- CHECK-NEXT:     signal inner : bit
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p2: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT:     _p3: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT:   local: work.leaf(a) [component cell]
-- CHECK-NEXT:     generic t : ?
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     port z : in bit
-- CHECK-NEXT:     signal inner : bit
-- CHECK-NEXT:     _p0: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p1: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives q
-- CHECK-NEXT:     _p2: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT:     _p3: assignment
-- CHECK-NEXT:       sensitivity z
-- CHECK-NEXT:       drives inner
-- CHECK-NEXT: t.vhd:317..318: error[DT0458]: port q is not resolved and has 2 sources: process _p0 and process _p1 (LRM 6.4.2.3) (in instance :top:local)
-- CHECK-NEXT: t.vhd:397..404: note: a source
-- CHECK-NEXT: t.vhd:407..414: note: a source
-- CHECK-NEXT: t.vhd:317..318: error[DT0458]: port q is not resolved and has 2 sources: process _p0 and process _p1 (LRM 6.4.2.3) (in instance :top:plain)
-- CHECK-NEXT: t.vhd:397..404: note: a source
-- CHECK-NEXT: t.vhd:407..414: note: a source
-- CHECK-NEXT: t.vhd:386..387: error[DT0458]: signal inner is not resolved and has 2 sources: process _p2 and process _p3 (LRM 6.4.2.3) (in instance :top:local)
-- CHECK-NEXT: t.vhd:417..428: note: a source
-- CHECK-NEXT: t.vhd:431..442: note: a source
-- CHECK-NEXT: t.vhd:386..387: error[DT0458]: signal inner is not resolved and has 2 sources: process _p2 and process _p3 (LRM 6.4.2.3) (in instance :top:plain)
-- CHECK-NEXT: t.vhd:417..428: note: a source
-- CHECK-NEXT: t.vhd:431..442: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package res is
  type bits is array (natural range <>) of bit;
  function any (b : bits) return bit;
  subtype wired is any bit;
end package;
package body res is
  function any (b : bits) return bit is
  begin
    return b(b'left);
  end function;
end package body;
entity leaf is
  generic (type t);
  port (q : out t; z : in t);
end entity;
architecture a of leaf is
  signal inner : t;
begin
  q <= z;
  q <= z;
  inner <= z;
  inner <= z;
end architecture;
use work.res.all;
entity top is
end entity;
architecture rtl of top is
  component cell is
    generic (type t);
    port (q : out t; z : in t);
  end component;
  signal s, d : bit;
  signal w : wired;
begin
  plain : entity work.leaf generic map (t => bit) port map (q => s, z => '0');
  resolved : entity work.leaf generic map (t => wired) port map (q => w, z => '0');
  named : entity work.leaf generic map (t => any bit) port map (q => open, z => '1');
  local : component cell generic map (t => bit) port map (q => d, z => '0');
end architecture;
configuration cfg of top is
  for rtl
    for local : cell
      use entity work.leaf(a);
    end for;
  end for;
end configuration;

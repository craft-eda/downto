-- Default binding takes the first visible entity of the component's name
-- (LRM 7.3.3): one directly visible (a); one a component declaration of
-- the same name hides (b); else the one in the library of the unit that
-- declares the component (c). Without one the instance is unbound, and
-- its implied block is not elaborated (LRM 14.5.4).
-- RUN: downto elab --top work.top util=u.vhd t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   by_hidden: util.cell(a) [component cell]
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   by_visible: work.thing(a) [component thing]
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   by_library: util.gadget(a) [component gadget]
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   visible_first: work.widget(a) [component widget]
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:   unbound: unbound [component nothing]
-- CHECK-NOT: {{[a-z]}}
-- FILE: u.vhd
entity cell is
  port (q : out bit);
end entity;
architecture a of cell is
begin
end architecture;
entity gadget is
  port (q : out bit);
end entity;
architecture a of gadget is
begin
end architecture;
entity widget is
  port (q : out bit);
end entity;
architecture a of widget is
begin
end architecture;
package pk is
  component thing is
    port (q : out bit);
  end component;
  component gadget is
    port (q : out bit);
  end component;
  component widget is
    port (q : out bit);
  end component;
  component nothing is
    port (q : out bit);
  end component;
end package;
-- FILE: t.vhd
entity thing is
  port (q : out bit);
end entity;
architecture a of thing is
begin
end architecture;
entity widget is
  port (q : out bit);
end entity;
architecture a of widget is
begin
end architecture;
library util;
use util.cell;
use work.thing;
use work.widget;
entity top is
end entity;
architecture rtl of top is
  component cell is
    port (q : out bit);
  end component;
  signal s : bit;
begin
  by_hidden : component cell port map (q => s);
  by_visible : component util.pk.thing port map (q => open);
  by_library : component util.pk.gadget port map (q => open);
  visible_first : component util.pk.widget port map (q => open);
  unbound : component util.pk.nothing port map (q => open);
end architecture;

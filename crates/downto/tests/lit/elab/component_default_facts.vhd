-- An unbound component instance is the fact instance PATH unbound, with no
-- scope; a bound one names its entity and architecture.
-- RUN: downto elab --format=facts --top work.top util=u.vhd t.vhd | FileCheck %s
-- CHECK: bounds :top s -
-- CHECK-NEXT: bounds :top:by_hidden q -
-- CHECK-NEXT: bounds :top:by_library q -
-- CHECK-NEXT: bounds :top:by_visible q -
-- CHECK-NEXT: bounds :top:visible_first q -
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: instance :top:by_hidden cell(a)
-- CHECK-NEXT: instance :top:by_library gadget(a)
-- CHECK-NEXT: instance :top:by_visible thing(a)
-- CHECK-NEXT: instance :top:unbound unbound
-- CHECK-NEXT: instance :top:visible_first widget(a)
-- CHECK-NEXT: port :top:by_hidden q out
-- CHECK-NEXT: port :top:by_library q out
-- CHECK-NEXT: port :top:by_visible q out
-- CHECK-NEXT: port :top:visible_first q out
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:by_hidden
-- CHECK-NEXT: scope :top:by_library
-- CHECK-NEXT: scope :top:by_visible
-- CHECK-NEXT: scope :top:visible_first
-- CHECK-NEXT: signal :top s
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

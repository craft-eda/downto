-- The attributes of types, subtypes, enumeration literals, physical units,
-- components, packages and groups name the declaration (DS-5, LRM 7.2). The name
-- of an integer or physical type is that of its first subtype (LRM 5.2.3.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: attribute work.top(rtl).n of signal i of work.top(rtl).inner : type 1 = 0 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).color : type 1 = 1 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).warm : type 1 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).width : type 1 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).green[return work.top(rtl).color] : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).'b'[return work.top(rtl).color] : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).mm : type 1 = 4 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).leaf : type 1 = 5 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).inner : type 1 = 6 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).both : type 1 = 7 at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  attribute n : integer;
  type color is (red, green, 'b');
  subtype warm is color range red to red;
  type width is range 0 to 7;
  type len is range 0 to 1000 units um; mm = 10 um; end units;
  component leaf is
    port (a : in bit);
  end component;
  package inner is
    signal i : bit;
    attribute n of i : signal is 0;
  end package;
  group pair is (signal, signal);
  signal s, t : bit;
  group both : pair (s, t);
  attribute n of color : type is 1;
  attribute n of warm, width : subtype is 2;
  attribute n of green, 'b' : literal is 3;
  attribute n of mm : units is 4;
  attribute n of leaf : component is 5;
  attribute n of inner : package is 6;
  attribute n of both : group is 7;
begin
end architecture;

-- A relative pathname starts at the innermost concurrent region that holds
-- the external name, and each `^` goes up to the region around it (LRM
-- 8.7): from a block, from a block in a block, from a generated block, and
-- from the architecture of an instance, whose `^` leaves the instance for
-- the region that instantiates it. Without `^` the first element is a
-- label of that region itself.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant base : natural = 40
-- CHECK-NEXT:   side: work.cell(rtl)
-- CHECK-NEXT:     generic id : natural = 7
-- CHECK-NEXT:     constant self : natural = 7
-- CHECK-NEXT:     constant up : natural = 40
-- CHECK-NEXT:     constant sib : natural = 7
-- CHECK-NEXT:     external constant ^.base : natural -> :top:base
-- CHECK-NEXT:     external constant ^.side.self : natural -> :top:side:self
-- CHECK-NEXT:   a: block
-- CHECK-NEXT:     constant here : natural = 1
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       constant v1 : natural = 1
-- CHECK-NEXT:       constant v2 : natural = 40
-- CHECK-NEXT:       constant v3 : natural = 7
-- CHECK-NEXT:       external constant ^.here : natural -> :top:a:here
-- CHECK-NEXT:       external constant ^.^.base : natural -> :top:base
-- CHECK-NEXT:       external constant ^.^.side.self : natural -> :top:side:self
-- CHECK-NEXT:       c: block
-- CHECK-NEXT:         constant deep : natural = 3
-- CHECK-NEXT:       constant_from_child: block
-- CHECK-NEXT:         constant v4 : natural = 3
-- CHECK-NEXT:         external constant ^.c.deep : natural -> :top:a:b:c:deep
-- CHECK-NEXT:     down: block
-- CHECK-NEXT:       constant v5 : natural = 3
-- CHECK-NEXT:       constant v8 : natural = 1
-- CHECK-NEXT:       external constant ^.b.c.deep : natural -> :top:a:b:c:deep
-- CHECK-NEXT:       external constant ^.here : natural -> :top:a:here
-- CHECK-NEXT:   own: block
-- CHECK-NEXT:     external constant c2.deep : natural -> :top:own:c2:deep
-- CHECK-NEXT:     c2: block
-- CHECK-NEXT:       constant deep : natural = 4
-- CHECK-NEXT:     later: block
-- CHECK-NEXT:       constant v10 : natural = 4
-- CHECK-NEXT:   g(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant mine : natural = 10
-- CHECK-NEXT:     peer: block
-- CHECK-NEXT:       constant v6 : natural = 10
-- CHECK-NEXT:       constant v7 : natural = 10
-- CHECK-NEXT:       external constant ^.mine : natural -> :top:g(1):mine
-- CHECK-NEXT:       external constant ^.^.g(1).mine : natural -> :top:g(1):mine
-- CHECK-NEXT:   g(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     constant mine : natural = 20
-- CHECK-NEXT:     peer: block
-- CHECK-NEXT:       constant v6 : natural = 20
-- CHECK-NEXT:       constant v7 : natural = 10
-- CHECK-NEXT:       external constant ^.mine : natural -> :top:g(2):mine
-- CHECK-NEXT:       external constant ^.^.g(1).mine : natural -> :top:g(1):mine
-- CHECK-NEXT:   late: work.cell(rtl)
-- CHECK-NEXT:     generic id : natural = 9
-- CHECK-NEXT:     constant self : natural = 9
-- CHECK-NEXT:     constant up : natural = 40
-- CHECK-NEXT:     constant sib : natural = 7
-- CHECK-NEXT:     external constant ^.base : natural -> :top:base
-- CHECK-NEXT:     external constant ^.side.self : natural -> :top:side:self
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (ID : natural := 0);
end entity;
architecture rtl of cell is
  constant SELF : natural := ID;
  constant UP : natural := << constant ^.base : natural >>;
  constant SIB : natural := << constant ^.side.self : natural >>;
begin
end architecture;

entity top is
end entity;
architecture rtl of top is
  constant BASE : natural := 40;
begin
  side : entity work.cell generic map (ID => 7);
  a : block
    constant here : natural := 1;
  begin
    b : block
      constant v1 : natural := << constant ^.here : natural >>;
      constant v2 : natural := << constant ^.^.base : natural >>;
      constant v3 : natural := << constant ^.^.side.self : natural >>;
    begin
      c : block
        constant deep : natural := 3;
      begin
      end block;
      constant_from_child : block
        constant v4 : natural := << constant ^.c.deep : natural >>;
      begin
      end block;
    end block;
    down : block
      constant v5 : natural := << constant ^.b.c.deep : natural >>;
      constant v8 : natural := << constant ^.here : natural >>;
    begin
    end block;
  end block;
  own : block
    alias v9 is << constant c2.deep : natural >>;
  begin
    c2 : block
      constant deep : natural := 4;
    begin
    end block;
    later : block
      constant v10 : natural := v9;
    begin
    end block;
  end block;
  g : for i in 1 to 2 generate
    constant mine : natural := i * 10;
  begin
    peer : block
      constant v6 : natural := << constant ^.mine : natural >>;
      constant v7 : natural := << constant ^.^.g(1).mine : natural >>;
    begin
    end block;
  end generate;
  late : entity work.cell generic map (ID => 9);
end architecture;

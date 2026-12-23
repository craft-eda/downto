-- An absolute pathname starts at the root design entity and names one
-- label after another down to the region that declares the object (LRM
-- 8.7): a direct entity instance, a block statement, a block nested in a
-- block, and an instance three levels down, each element the label of a
-- concurrent statement of the region before it. Each external name is
-- listed in the region it appears in with its class, its pathname, its
-- subtype and the path of the object it is bound to; a constant read
-- through one has the object's value, and a composite name without index
-- ranges takes them from the object.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant one : natural = 1
-- CHECK-NEXT:   m: work.mid(rtl)
-- CHECK-NEXT:     constant size : natural = 6
-- CHECK-NEXT:     deep: work.leaf(rtl)
-- CHECK-NEXT:       generic depth : natural = 6
-- CHECK-NEXT:       signal data : bit_vector(5 downto 0)
-- CHECK-NEXT:       constant last : natural = 5
-- CHECK-NEXT:     outer: block
-- CHECK-NEXT:       signal flag : boolean
-- CHECK-NEXT:       inner: block
-- CHECK-NEXT:         constant mark : integer = -3
-- CHECK-NEXT:   l: work.leaf(rtl)
-- CHECK-NEXT:     generic depth : natural = 3
-- CHECK-NEXT:     signal data : bit_vector(2 downto 0)
-- CHECK-NEXT:     constant last : natural = 2
-- CHECK-NEXT:   probe: block
-- CHECK-NEXT:     constant from_leaf : natural = 2
-- CHECK-NEXT:     constant from_deep : natural = 5
-- CHECK-NEXT:     constant from_inner : integer = -3
-- CHECK-NEXT:     constant from_root : natural = 1
-- CHECK-NEXT:     signal copy : bit_vector(5 downto 0)
-- CHECK-NEXT:     external constant .top.l.last : natural -> :top:l:last
-- CHECK-NEXT:     external constant .top.m.deep.last : natural -> :top:m:deep:last
-- CHECK-NEXT:     external constant .top.m.outer.inner.mark : integer -> :top:m:outer:inner:mark
-- CHECK-NEXT:     external constant .top.one : natural -> :top:one
-- CHECK-NEXT:     external signal .top.l.data : bit_vector -> :top:l:data
-- CHECK-NEXT:     external signal .top.m.deep.data : bit_vector(5 downto 0) -> :top:m:deep:data
-- CHECK-NEXT:     external signal .top.m.outer.flag : boolean -> :top:m:outer:flag
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (DEPTH : natural := 1);
end entity;
architecture rtl of leaf is
  signal data : bit_vector(DEPTH - 1 downto 0);
  constant LAST : natural := DEPTH - 1;
begin
end architecture;

entity mid is
end entity;
architecture rtl of mid is
  constant SIZE : natural := 6;
begin
  deep : entity work.leaf generic map (DEPTH => SIZE);
  outer : block
    signal flag : boolean;
  begin
    inner : block
      constant MARK : integer := -3;
    begin
    end block;
  end block;
end architecture;

entity top is
end entity;
architecture rtl of top is
  constant ONE : natural := 1;
begin
  m : entity work.mid;
  l : entity work.leaf generic map (DEPTH => 3);
  probe : block
    constant from_leaf : natural := << constant .top.l.last : natural >>;
    constant from_deep : natural := << constant .top.m.deep.last : natural >>;
    constant from_inner : integer := << constant .top.m.outer.inner.mark : integer >>;
    constant from_root : natural := << constant .top.one : natural >>;
    alias data_l is << signal .top.l.data : bit_vector >>;
    alias data_d is << signal .top.m.deep.data : bit_vector(5 downto 0) >>;
    alias flag is << signal .top.m.outer.flag : boolean >>;
    signal copy : bit_vector(from_deep downto 0);
  begin
  end block;
end architecture;

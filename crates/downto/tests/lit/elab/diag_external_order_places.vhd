-- Every place that reads an external name during elaboration reads it in
-- order (LRM 14.2): the initial values of constants and signals, a function
-- called by one, a subtype constraint, the prefix of an attribute, the
-- actuals of a package instance, of a block header and of an instance,
-- whole or by parts, and the range and condition of generate statements.
-- Each names objects of an instance elaborated after it, and each read is
-- reported where it is.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant c_init : ?
-- CHECK-NEXT:   signal s_init : integer
-- CHECK-NEXT:   constant c_call : ?
-- CHECK-NEXT:   constant c_attr : ?
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external signal .top.later.s : bit_vector -> :top:later:s
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external signal .top.later.s : bit_vector -> :top:later:s
-- CHECK-NEXT:   external signal .top.later.s : bit_vector -> :top:later:s
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:   m_generic: work.leaf(a)
-- CHECK-NEXT:     generic g : ?
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   m_port: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   m_slice: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     generic bg : ?
-- CHECK-NEXT:   gf: not elaborated
-- CHECK-NEXT:   gi: not elaborated
-- CHECK-NEXT:   later: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     signal s : bit_vector(3 downto 0)
-- CHECK-NEXT: t.vhd:395..432: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:481..518: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:549..586: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:615..652: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:733..771: error[DT0465]: s at :top:later:s is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:826..863: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:921..958: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:1004..1042: error[DT0465]: s at :top:later:s is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:1101..1139: error[DT0465]: s at :top:later:s is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:1240..1277: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:1322..1359: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:1403..1440: error[DT0465]: g at :top:later:g is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  generic (g : integer := 3);
  port (d : in bit_vector(3 downto 0) := (others => '0'));
end entity;
architecture a of leaf is
  signal s : bit_vector(3 downto 0);
begin
end architecture;
package gp is
  generic (w : natural);
  constant k : natural := w;
end package;
entity top is
end entity;
architecture rtl of top is
  function twice return integer is
  begin
    return 2 * << constant .top.later.g : integer >>;
  end function;
  constant c_init : integer := << constant .top.later.g : integer >>;
  signal s_init : integer := << constant .top.later.g : integer >>;
  subtype st is bit_vector(<< constant .top.later.g : integer >> downto 0);
  constant c_call : integer := twice;
  constant c_attr : integer := << signal .top.later.s : bit_vector >>'length;
  package pi is new work.gp generic map (w => << constant .top.later.g : integer >>);
begin
  m_generic : entity work.leaf generic map (g => << constant .top.later.g : integer >>);
  m_port : entity work.leaf port map (d => << signal .top.later.s : bit_vector >>);
  m_slice : entity work.leaf port map (d(1 downto 0) => << signal .top.later.s : bit_vector >>(1 downto 0), d(3 downto 2) => "00");
  b : block
    generic (bg : integer);
    generic map (bg => << constant .top.later.g : integer >>);
  begin
  end block;
  gf : for i in 0 to << constant .top.later.g : integer >> generate
  begin
  end generate;
  gi : if << constant .top.later.g : integer >> = 3 generate
  begin
  end generate;
  later : entity work.leaf;
end architecture;

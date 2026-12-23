-- The places of diag_external_order_places.vhd, in a block after the
-- instance whose objects they name, read them in order (LRM 14.2), and the
-- values they read are known.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   later: work.leaf(a)
-- CHECK-NEXT:     generic g : integer = 3
-- CHECK-NEXT:     port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:     signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:   user: block
-- CHECK-NEXT:     constant c_init : integer = 3
-- CHECK-NEXT:     signal s_init : integer
-- CHECK-NEXT:     constant c_call : integer = 6
-- CHECK-NEXT:     constant c_attr : integer = 4
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external signal .top.later.s : bit_vector -> :top:later:s
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external signal .top.later.s : bit_vector -> :top:later:s
-- CHECK-NEXT:     external signal .top.later.s : bit_vector -> :top:later:s
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     external constant .top.later.g : integer -> :top:later:g
-- CHECK-NEXT:     m_generic: work.leaf(a)
-- CHECK-NEXT:       generic g : integer = 3
-- CHECK-NEXT:       port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:       signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:     m_port: work.leaf(a)
-- CHECK-NEXT:       generic g : integer = 3
-- CHECK-NEXT:       port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:       signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:     m_slice: work.leaf(a)
-- CHECK-NEXT:       generic g : integer = 3
-- CHECK-NEXT:       port d : in bit_vector(3 downto 0)
-- CHECK-NEXT:       signal s : bit_vector(3 downto 0)
-- CHECK-NEXT:     b: block
-- CHECK-NEXT:       generic bg : integer = 3
-- CHECK-NEXT:     gf(0): for generate
-- CHECK-NEXT:       constant i : integer = 0
-- CHECK-NEXT:     gf(1): for generate
-- CHECK-NEXT:       constant i : integer = 1
-- CHECK-NEXT:     gf(2): for generate
-- CHECK-NEXT:       constant i : integer = 2
-- CHECK-NEXT:     gf(3): for generate
-- CHECK-NEXT:       constant i : integer = 3
-- CHECK-NEXT:     gi: if generate, alternative 1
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
begin
  later : entity work.leaf;
  user : block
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
  end block;
end architecture;

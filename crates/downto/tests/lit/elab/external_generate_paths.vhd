-- A pathname element names a for generate statement with the value of its
-- parameter, a globally static expression of the parameter's type, or a
-- universal integer one for an integer parameter (LRM 8.7, 12.5); it names
-- an if or case generate statement by its label alone, which leads to the
-- block of the alternative it represents. Elements nest through generated
-- blocks to an instance in one, and the parameter is itself an object of
-- its block (LRM 14.5.3). An enumeration parameter is named by its
-- literal, a descending range by any value in it, and a value computed
-- from constants and attributes is as good as a literal.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant n : natural = 3
-- CHECK-NEXT:   row(0): for generate
-- CHECK-NEXT:     constant r : integer = 0
-- CHECK-NEXT:     col(2): for generate
-- CHECK-NEXT:       constant c : integer = 2
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 2
-- CHECK-NEXT:         constant tag : natural = 2
-- CHECK-NEXT:     col(1): for generate
-- CHECK-NEXT:       constant c : integer = 1
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 1
-- CHECK-NEXT:         constant tag : natural = 1
-- CHECK-NEXT:     col(0): for generate
-- CHECK-NEXT:       constant c : integer = 0
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 0
-- CHECK-NEXT:         constant tag : natural = 0
-- CHECK-NEXT:     odd: if generate, no block
-- CHECK-NEXT:   row(1): for generate
-- CHECK-NEXT:     constant r : integer = 1
-- CHECK-NEXT:     col(2): for generate
-- CHECK-NEXT:       constant c : integer = 2
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 12
-- CHECK-NEXT:         constant tag : natural = 12
-- CHECK-NEXT:     col(1): for generate
-- CHECK-NEXT:       constant c : integer = 1
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 11
-- CHECK-NEXT:         constant tag : natural = 11
-- CHECK-NEXT:     col(0): for generate
-- CHECK-NEXT:       constant c : integer = 0
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 10
-- CHECK-NEXT:         constant tag : natural = 10
-- CHECK-NEXT:     odd: if generate, alternative 1
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 101
-- CHECK-NEXT:         constant tag : natural = 101
-- CHECK-NEXT:   row(2): for generate
-- CHECK-NEXT:     constant r : integer = 2
-- CHECK-NEXT:     col(2): for generate
-- CHECK-NEXT:       constant c : integer = 2
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 22
-- CHECK-NEXT:         constant tag : natural = 22
-- CHECK-NEXT:     col(1): for generate
-- CHECK-NEXT:       constant c : integer = 1
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 21
-- CHECK-NEXT:         constant tag : natural = 21
-- CHECK-NEXT:     col(0): for generate
-- CHECK-NEXT:       constant c : integer = 0
-- CHECK-NEXT:       u: work.cell(rtl)
-- CHECK-NEXT:         generic id : natural = 20
-- CHECK-NEXT:         constant tag : natural = 20
-- CHECK-NEXT:     odd: if generate, no block
-- CHECK-NEXT:   lanes(north): for generate
-- CHECK-NEXT:     constant l : lane_t = north
-- CHECK-NEXT:     u: work.cell(rtl)
-- CHECK-NEXT:       generic id : natural = 0
-- CHECK-NEXT:       constant tag : natural = 0
-- CHECK-NEXT:   lanes(east): for generate
-- CHECK-NEXT:     constant l : lane_t = east
-- CHECK-NEXT:     u: work.cell(rtl)
-- CHECK-NEXT:       generic id : natural = 1
-- CHECK-NEXT:       constant tag : natural = 1
-- CHECK-NEXT:   lanes(south): for generate
-- CHECK-NEXT:     constant l : lane_t = south
-- CHECK-NEXT:     u: work.cell(rtl)
-- CHECK-NEXT:       generic id : natural = 2
-- CHECK-NEXT:       constant tag : natural = 2
-- CHECK-NEXT:   lanes(west): for generate
-- CHECK-NEXT:     constant l : lane_t = west
-- CHECK-NEXT:     u: work.cell(rtl)
-- CHECK-NEXT:       generic id : natural = 3
-- CHECK-NEXT:       constant tag : natural = 3
-- CHECK-NEXT:   pick: case generate, alternative 2
-- CHECK-NEXT:     u: work.cell(rtl)
-- CHECK-NEXT:       generic id : natural = 999
-- CHECK-NEXT:       constant tag : natural = 999
-- CHECK-NEXT:   probe: block
-- CHECK-NEXT:     constant a : natural = 21
-- CHECK-NEXT:     constant b : natural = 101
-- CHECK-NEXT:     constant c : natural = 2
-- CHECK-NEXT:     constant d : natural = 3
-- CHECK-NEXT:     constant e : natural = 999
-- CHECK-NEXT:     constant f : integer = 1
-- CHECK-NEXT:     constant g : lane_t = east
-- CHECK-NEXT:     external constant .top.row(2).col(1).u.tag : natural -> :top:row(2):col(1):u:tag
-- CHECK-NEXT:     external constant .top.row(1).odd.u.tag : natural -> :top:row(1):odd:u:tag
-- CHECK-NEXT:     external constant .top.lanes(south).u.tag : natural -> :top:lanes(south):u:tag
-- CHECK-NEXT:     external constant .top.lanes(west).u.tag : natural -> :top:lanes(west):u:tag
-- CHECK-NEXT:     external constant .top.pick.u.tag : natural -> :top:pick:u:tag
-- CHECK-NEXT:     external constant .top.row(1).r : integer -> :top:row(1):r
-- CHECK-NEXT:     external constant .top.lanes(east).l : lane_t -> :top:lanes(east):l
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (ID : natural := 0);
end entity;
architecture rtl of cell is
  constant TAG : natural := ID;
begin
end architecture;

entity top is
end entity;
architecture rtl of top is
  type lane_t is (north, east, south, west);
  constant N : natural := 3;
begin
  row : for r in 0 to N - 1 generate
    col : for c in N - 1 downto 0 generate
      u : entity work.cell generic map (ID => r * 10 + c);
    end generate;
    odd : if r mod 2 = 1 generate
      u : entity work.cell generic map (ID => 100 + r);
    end generate;
  end generate;
  lanes : for l in lane_t generate
    u : entity work.cell generic map (ID => lane_t'pos(l));
  end generate;
  pick : case N generate
    when 1 => u : entity work.cell generic map (ID => 1);
    when others => u : entity work.cell generic map (ID => 999);
  end generate;
  probe : block
    constant a : natural := << constant .top.row(2).col(1).u.tag : natural >>;
    constant b : natural := << constant .top.row(N - 2).odd.u.tag : natural >>;
    constant c : natural := << constant .top.lanes(south).u.tag : natural >>;
    constant d : natural := << constant .top.lanes(lane_t'high).u.tag : natural >>;
    constant e : natural := << constant .top.pick.u.tag : natural >>;
    constant f : integer := << constant .top.row(1).r : integer >>;
    constant g : lane_t := << constant .top.lanes(east).l : lane_t >>;
  begin
  end block;
end architecture;

-- The value of an external constant is that of its object, viewed with
-- the subtype of the name (LRM 8.7), wherever elaboration reads it: in a
-- declaration, a generic map, the range of a for generate statement, the
-- condition of an if generate statement and the expression of a case
-- generate statement, a declaration of a process, and a declaration of a
-- block a generate statement represents. Each value is read after its
-- object is elaborated (LRM 14.2).
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   external constant .top.cfg.count : positive -> :top:cfg:count
-- CHECK-NEXT:   external constant .top.cfg.lanes : positive -> :top:cfg:lanes
-- CHECK-NEXT:   external constant .top.cfg.on_off : boolean -> :top:cfg:on_off
-- CHECK-NEXT:   external constant .top.cfg.mode : natural -> :top:cfg:mode
-- CHECK-NEXT:   external constant .top.cfg.name : string -> :top:cfg:name
-- CHECK-NEXT:   external constant .top.cfg.count : positive -> :top:cfg:count
-- CHECK-NEXT:   cfg: work.cfg_e(rtl)
-- CHECK-NEXT:     generic lanes : positive = 3
-- CHECK-NEXT:     generic mode : natural = 2
-- CHECK-NEXT:     constant count : positive = 6
-- CHECK-NEXT:     constant name : string(1 to 4) = "unit" (1 to 4)
-- CHECK-NEXT:     constant on_off : boolean = true
-- CHECK-NEXT:   w: work.worker(rtl)
-- CHECK-NEXT:     generic n : positive = 6
-- CHECK-NEXT:     signal regs : bit_vector(5 downto 0)
-- CHECK-NEXT:   lanes(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant scaled : natural = 6
-- CHECK-NEXT:     external constant .top.cfg.count : positive -> :top:cfg:count
-- CHECK-NEXT:   lanes(2): for generate
-- CHECK-NEXT:     constant i : integer = 2
-- CHECK-NEXT:     constant scaled : natural = 12
-- CHECK-NEXT:     external constant .top.cfg.count : positive -> :top:cfg:count
-- CHECK-NEXT:   lanes(3): for generate
-- CHECK-NEXT:     constant i : integer = 3
-- CHECK-NEXT:     constant scaled : natural = 18
-- CHECK-NEXT:     external constant .top.cfg.count : positive -> :top:cfg:count
-- CHECK-NEXT:   maybe: if generate, alternative 1
-- CHECK-NEXT:     u: work.worker(rtl)
-- CHECK-NEXT:       generic n : positive = 1
-- CHECK-NEXT:       signal regs : bit_vector(0 downto 0)
-- CHECK-NEXT:   pick: case generate, alternative 2
-- CHECK-NEXT:     two: work.worker(rtl)
-- CHECK-NEXT:       generic n : positive = 22
-- CHECK-NEXT:       signal regs : bit_vector(21 downto 0)
-- CHECK-NEXT:   p: process
-- CHECK-NEXT:     constant label_text : string(1 to 4) = "unit" (1 to 4)
-- CHECK-NEXT:     constant twice : positive = 12
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cfg_e is
  generic (LANES : positive := 2; MODE : natural := 1);
end entity;
architecture rtl of cfg_e is
  constant COUNT : positive := LANES * 2;
  constant NAME : string := "unit";
  constant ON_OFF : boolean := MODE > 0;
begin
end architecture;

entity worker is
  generic (N : positive := 1);
end entity;
architecture rtl of worker is
  signal regs : bit_vector(N - 1 downto 0);
begin
end architecture;

entity top is
end entity;
architecture rtl of top is
begin
  cfg : entity work.cfg_e generic map (LANES => 3, MODE => 2);
  w : entity work.worker generic map (N => << constant .top.cfg.count : positive >>);
  lanes : for i in 1 to << constant .top.cfg.lanes : positive >> generate
    constant scaled : natural := i * << constant .top.cfg.count : positive >>;
  begin
  end generate;
  maybe : if << constant .top.cfg.on_off : boolean >> generate
    u : entity work.worker generic map (N => 1);
  end generate;
  pick : case << constant .top.cfg.mode : natural >> generate
    when 1 => one : entity work.worker generic map (N => 11);
    when 2 => two : entity work.worker generic map (N => 22);
    when others => none : entity work.worker generic map (N => 33);
  end generate;
  p : process is
    constant label_text : string := << constant .top.cfg.name : string >>;
    constant twice : positive := 2 * << constant .top.cfg.count : positive >>;
  begin
    wait;
  end process;
end architecture;

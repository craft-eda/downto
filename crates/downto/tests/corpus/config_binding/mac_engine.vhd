-- Dot product of TERMS operand pairs. The structural architecture uses
-- components whose bindings come from a configuration specification (the
-- multipliers) and from configuration declarations (the adders).
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.mac_pkg.all;

entity mac_engine is
  generic (
    WIDTH : positive := 8;
    TERMS : positive := 4);
  port (
    clk, rst, start : in  std_ulogic;
    a_in, b_in      : in  operand_array_t(0 to TERMS - 1)(WIDTH - 1 downto 0);
    result          : out unsigned(result_width(WIDTH, TERMS) - 1 downto 0);
    done            : out std_ulogic);
end entity mac_engine;

architecture structural of mac_engine is
  constant RW : positive := result_width(WIDTH, TERMS);

  component mul_comp is
    generic (N : positive);
    port (
      l, r : in  unsigned(N - 1 downto 0);
      prod : out unsigned(2 * N - 1 downto 0));
  end component mul_comp;

  component add_comp is
    generic (N : positive);
    port (
      p, q  : in  unsigned(N - 1 downto 0);
      total : out unsigned(N - 1 downto 0));
  end component add_comp;

  type partial_t is array (0 to TERMS - 1) of unsigned(RW - 1 downto 0);

  signal products, sums : partial_t;
  signal a_reg, b_reg   : operand_array_t(0 to TERMS - 1)(WIDTH - 1 downto 0);
  signal busy           : std_ulogic;
begin
  products_gen : for i in 0 to TERMS - 1 generate
    signal product : unsigned(2 * WIDTH - 1 downto 0);
    for mul_i : mul_comp
      use entity work.multiplier(shift_add)
      generic map (WIDTH => N)
      port map (a => l, b => r, p => prod);
  begin
    mul_i : component mul_comp
      generic map (N => WIDTH)
      port map (l => a_reg(i), r => b_reg(i), prod => product);
    products(i) <= resize(product, RW);
  end generate products_gen;

  sums(0) <= products(0);

  chain : for i in 1 to TERMS - 1 generate
    add_i : add_comp
      generic map (N => RW)
      port map (p => sums(i - 1), q => products(i), total => sums(i));
  end generate chain;

  control : process (clk) is
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        busy   <= '0';
        result <= (others => '0');
      elsif start = '1' then
        a_reg <= a_in;
        b_reg <= b_in;
        busy  <= '1';
      elsif busy = '1' then
        result <= sums(TERMS - 1);
        done   <= '1';
        busy   <= '0';
      end if;
    end if;
  end process control;
end architecture structural;

architecture behavioural of mac_engine is
begin
  control : process (clk) is
    variable a_reg, b_reg : operand_array_t(0 to TERMS - 1)(WIDTH - 1 downto 0);
    variable busy         : boolean := false;
    variable acc          : unsigned(result'range);
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        busy   := false;
        result <= (others => '0');
      elsif start = '1' then
        a_reg := a_in;
        b_reg := b_in;
        busy  := true;
      elsif busy then
        acc := (others => '0');
        for i in a_reg'range loop
          acc := acc + a_reg(i) * b_reg(i);
        end loop;
        result <= acc;
        done   <= '1';
        busy   := false;
      end if;
    end if;
  end process control;
end architecture behavioural;

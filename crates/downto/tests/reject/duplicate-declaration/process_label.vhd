library ieee;
use ieee.std_logic_1164.all;

entity dual_sampler is
  port (
    clk_a, clk_b : in  std_ulogic;
    a_in, b_in   : in  std_ulogic_vector(7 downto 0);
    a_out, b_out : out std_ulogic_vector(7 downto 0)
  );
end entity dual_sampler;

architecture rtl of dual_sampler is
begin
  sample : process (clk_a) is
  begin
    if rising_edge(clk_a) then
      a_out <= a_in;
    end if;
  end process sample;

  sample : process (clk_b) is
  begin
    if rising_edge(clk_b) then
      b_out <= b_in;
    end if;
  end process;

  assert true report "dual-clock sampler" severity note;
end architecture rtl;

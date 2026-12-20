-- Modular accumulator built on the truncating, wrapping fixed-point package
-- instance. Ports carry raw vectors in the sfixed(3 downto -12) format.
library ieee;
use ieee.std_logic_1164.all;
library cond_lib;
use cond_lib.fixed_wrap_pkg.all;

entity wrap_integrator is
  generic (LEAK_SHIFT : natural := 0);
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    en    : in  std_ulogic;
    x     : in  std_ulogic_vector(15 downto 0);
    total : out std_ulogic_vector(15 downto 0)
  );
end entity wrap_integrator;

architecture rtl of wrap_integrator is
  subtype acc_t is sfixed(3 downto -12);
  signal acc : acc_t := (others => '0');
begin
  integrate : process (clk) is
    variable inc : acc_t;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        acc <= (others => '0');
      elsif en = '1' then
        inc := to_sfixed(x, acc_t'high, acc_t'low);
        if LEAK_SHIFT = 0 then
          acc <= resize(acc + inc, acc_t'high, acc_t'low);
        else
          acc <= resize(acc + inc - (acc sra LEAK_SHIFT), acc_t'high, acc_t'low);
        end if;
      end if;
    end if;
  end process integrate;
  total <= to_slv(acc);
end architecture rtl;

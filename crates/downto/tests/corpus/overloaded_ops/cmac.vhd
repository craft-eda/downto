library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library math;
use math.cplx_pkg.all;

entity cmac is
  generic (
    WIDTH     : positive := 12;
    GUARD     : natural := 4;
    CONJUGATE : boolean := false
  );
  port (
    clk   : in  std_ulogic;
    clear : in  std_ulogic;
    en    : in  std_ulogic;
    a     : in  cplx(re(WIDTH - 1 downto 0), im(WIDTH - 1 downto 0));
    b     : in  cplx(re(WIDTH - 1 downto 0), im(WIDTH - 1 downto 0));
    acc   : out cplx(re(2 * WIDTH + GUARD - 1 downto 0), im(2 * WIDTH + GUARD - 1 downto 0));
    mag   : out unsigned(2 * WIDTH + GUARD downto 0)
  );
end entity cmac;

architecture rtl of cmac is
  constant ACC_W : positive := 2 * WIDTH + GUARD;
  subtype acc_t is cplx(re(ACC_W - 1 downto 0), im(ACC_W - 1 downto 0));
  constant ZERO : acc_t := resize(to_cplx(0, 0), ACC_W);
  signal sum : acc_t := ZERO;
begin
  mac : process (clk) is
    variable product : cplx(re(2 * WIDTH downto 0), im(2 * WIDTH downto 0));
  begin
    if rising_edge(clk) then
      if clear = '1' then
        sum <= ZERO;
      elsif en = '1' then
        if CONJUGATE then
          product := resize(a * conj(b), 2 * WIDTH + 1);
        else
          product := a * b;
        end if;
        sum <= resize(sum + product, ACC_W);
      end if;
    end if;
  end process mac;

  acc <= sum;
  mag <= abs sum;
end architecture rtl;

-- One registered scrambler or descrambler lane.
library ieee;
use ieee.std_logic_1164.all;
use work.scr_pkg.all;

entity scrambler_lane is
  generic (
    POLY_SEL   : natural  := 0;
    WIDTH      : positive := 16;
    RX_MODE    : boolean  := false;
    SEED       : natural  := 1);
  port (
    clk, rst : in  std_ulogic;
    en       : in  std_ulogic;
    din      : in  std_ulogic_vector(WIDTH - 1 downto 0);
    dout     : out std_ulogic_vector(WIDTH - 1 downto 0));
end entity scrambler_lane;

architecture rtl of scrambler_lane is
  constant P : poly_t := poly(POLY_SEL);
  signal state : state_t := seed_state(P, SEED);
begin
  direction : if tx : not RX_MODE generate
    run : process (clk) is
      variable r : step_t(word(WIDTH - 1 downto 0));
    begin
      if rising_edge(clk) then
        if rst = '1' then
          state <= seed_state(P, SEED);
          dout  <= (others => '0');
        elsif en = '1' then
          r     := scramble(P, state, din);
          state <= r.state;
          dout  <= r.word;
        end if;
      end if;
    end process run;
  else rx : generate
    run : process (clk) is
      variable r : step_t(word(WIDTH - 1 downto 0));
    begin
      if rising_edge(clk) then
        if rst = '1' then
          state <= seed_state(P, SEED);
          dout  <= (others => '0');
        elsif en = '1' then
          r     := descramble(P, state, din);
          state <= r.state;
          dout  <= r.word;
        end if;
      end if;
    end process run;
  end generate direction;
end architecture rtl;

-- gshare direction predictor: a pattern history table indexed by the
-- program counter XOR the global outcome history.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library bp_lib;
use bp_lib.bp_pkg.all;

entity gshare is
  generic (
    INDEX_BITS : positive := 8;
    HIST_BITS  : positive := 6
  );
  port (
    clk          : in  std_ulogic;
    pc           : in  pc_t;
    taken        : out boolean;
    index        : out natural;
    update       : in  std_ulogic;
    update_index : in  natural;
    outcome      : in  boolean
  );
end entity gshare;

architecture rtl of gshare is
  signal pht     : pht_array(0 to 2 ** INDEX_BITS - 1) := (others => weak_not_taken);
  signal history : unsigned(HIST_BITS - 1 downto 0) := (others => '0');

  function bit_of(b : boolean) return std_ulogic is
  begin
    if b then
      return '1';
    end if;
    return '0';
  end function bit_of;

  attribute ram_style of pht : signal is "block";
  attribute reset_value of pht : signal is weak_not_taken;
begin
  index <= gshare_index(pc, history, INDEX_BITS);
  taken <= predicts_taken(pht(gshare_index(pc, history, INDEX_BITS)));

  learn : process (clk) is
  begin
    if rising_edge(clk) and update = '1' then
      pht(update_index) <= train(pht(update_index), outcome);
      history <= history(HIST_BITS - 2 downto 0) & bit_of(outcome);
    end if;
  end process learn;
end architecture rtl;

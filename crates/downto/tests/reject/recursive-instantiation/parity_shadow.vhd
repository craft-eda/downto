library ieee;
use ieee.std_logic_1164.all;

entity parity_track is
  port (
    clk    : in  std_ulogic;
    clear  : in  std_ulogic;
    din    : in  std_ulogic;
    parity : out std_ulogic;
    fault  : out std_ulogic
  );
end entity parity_track;

architecture checked of parity_track is
  component parity_track is
    port (
      clk    : in  std_ulogic;
      clear  : in  std_ulogic;
      din    : in  std_ulogic;
      parity : out std_ulogic;
      fault  : out std_ulogic
    );
  end component parity_track;
  signal acc        : std_ulogic := '0';
  signal ref_parity : std_ulogic;
begin
  acc <= '0' when clear = '1' else acc xor din when rising_edge(clk);

  reference : component parity_track port map (clk, clear, din, ref_parity, open);

  parity <= acc;
  fault  <= acc xor ref_parity;
end architecture checked;

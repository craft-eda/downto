-- A bank of CIC decimators for a multi-channel front end. Channels share the
-- clock and decimation phase; each lane is a component instance whose
-- binding is chosen by the configuration below.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library cic_lib;
use cic_lib.cic_pkg.all;

entity cic_bank is
  generic (
    CHANNELS : positive := 4;
    IN_WIDTH : positive := 10;
    STAGES   : positive := 4;
    RATIO    : positive := 16
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    in_data   : in  signed(CHANNELS * IN_WIDTH - 1 downto 0);
    out_valid : out std_ulogic;
    out_data  : out signed(CHANNELS * acc_width(IN_WIDTH, STAGES, RATIO) - 1 downto 0)
  );
end entity cic_bank;

architecture structural of cic_bank is
  constant OW : positive := acc_width(IN_WIDTH, STAGES, RATIO);

  component cic_lane is
    generic (
      IN_WIDTH : positive;
      STAGES   : positive;
      RATIO    : positive
    );
    port (
      clk       : in  std_ulogic;
      rst       : in  std_ulogic;
      in_valid  : in  std_ulogic;
      in_data   : in  signed(IN_WIDTH - 1 downto 0);
      out_valid : out std_ulogic;
      out_data  : out signed(acc_width(IN_WIDTH, STAGES, RATIO) - 1 downto 0)
    );
  end component cic_lane;

  signal lane_valid : std_ulogic_vector(0 to CHANNELS - 1);
begin
  lanes : for ch in 0 to CHANNELS - 1 generate
    lane : cic_lane
      generic map (IN_WIDTH => IN_WIDTH, STAGES => STAGES, RATIO => RATIO)
      port map (
        clk       => clk,
        rst       => rst,
        in_valid  => in_valid,
        in_data   => in_data((ch + 1) * IN_WIDTH - 1 downto ch * IN_WIDTH),
        out_valid => lane_valid(ch),
        out_data  => out_data((ch + 1) * OW - 1 downto ch * OW));
  end generate lanes;

  -- All lanes decimate in lock step; lane 0 speaks for the bank.
  out_valid <= lane_valid(0);

  lockstep : process (clk) is
  begin
    if rising_edge(clk) then
      assert lane_valid = (lane_valid'range => lane_valid(0))
        report "cic_bank: lanes out of step" severity failure;
    end if;
  end process lockstep;
end architecture structural;

configuration cic_bank_cfg of cic_bank is
  for structural
    for lanes
      for lane : cic_lane
        use entity cic_lib.cic_decimator(rtl)
          generic map (IN_WIDTH => IN_WIDTH, STAGES => STAGES, RATIO => RATIO);
      end for;
    end for;
  end for;
end configuration cic_bank_cfg;

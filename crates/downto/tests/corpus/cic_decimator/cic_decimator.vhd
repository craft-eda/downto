-- N-stage CIC decimator with unit differential delay. Integrators run at the
-- input rate in one cascaded variable update; combs run once per output.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library cic_lib;
use cic_lib.cic_pkg.all;

entity cic_decimator is
  generic (
    IN_WIDTH : positive := 8;
    STAGES   : positive := 3;
    RATIO    : positive := 8
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    in_data   : in  signed(IN_WIDTH - 1 downto 0);
    out_valid : out std_ulogic;
    out_data  : out signed(acc_width(IN_WIDTH, STAGES, RATIO) - 1 downto 0)
  );
end entity cic_decimator;

architecture rtl of cic_decimator is
  constant W : positive := acc_width(IN_WIDTH, STAGES, RATIO);
  subtype acc_t is signed(W - 1 downto 0);
  type acc_array is array (natural range <>) of acc_t;

  signal integ   : acc_array(1 to STAGES) := (others => (others => '0'));
  signal delays  : acc_array(1 to STAGES) := (others => (others => '0'));
  signal phase   : natural range 0 to RATIO - 1 := 0;

  attribute stage_role of integ  : signal is "integrator chain";
  attribute stage_role of delays : signal is "comb delay line";
begin
  assert W <= 62
    report "cic_decimator: accumulator width " & integer'image(W) & " too wide"
    severity failure;

  main : process (clk) is
    variable acc    : acc_array(0 to STAGES);
    variable comb_v : acc_t;
    variable prev   : acc_t;
    variable dl     : acc_array(1 to STAGES);
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      if rst = '1' then
        integ  <= (others => (others => '0'));
        delays <= (others => (others => '0'));
        phase  <= 0;
      elsif in_valid = '1' then
        acc(0) := resize(in_data, W);
        integrate : for k in 1 to STAGES loop
          acc(k) := integ(k) + acc(k - 1);
        end loop integrate;
        integ <= acc(1 to STAGES);
        if phase = RATIO - 1 then
          phase  <= 0;
          comb_v := acc(STAGES);
          dl     := delays;
          combs : for k in dl'range loop
            prev   := dl(k);
            dl(k)  := comb_v;
            comb_v := comb_v - prev;
          end loop combs;
          delays    <= dl;
          out_data  <= comb_v;
          out_valid <= '1';
        else
          phase <= phase + 1;
        end if;
      end if;
    end if;
  end process main;
end architecture rtl;

-- MDIO station management master. MDC is the system clock divided by
-- 2 * MDC_HALF; the master changes MDIO after falling edges of MDC and
-- samples it at rising edges.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.mdio_pkg.all;

entity mdio_master is
  generic (
    MDC_HALF : positive := 4
  );
  port (
    clk        : in    std_ulogic;
    rst        : in    std_ulogic;
    req        : in    request_t;
    req_valid  : in    std_ulogic;
    req_ready  : out   std_ulogic;
    resp_data  : out   reg_data_t;
    resp_valid : out   std_ulogic;
    resp_error : out   std_ulogic;
    mdc        : out   std_ulogic;
    mdio       : inout std_logic
  );
end entity mdio_master;

architecture rtl of mdio_master is
  signal active    : boolean := false;
  signal current   : request_t;
  signal frame     : std_ulogic_vector(0 to 63);
  signal index     : bit_index_t := (others => '0');
  signal region    : region_t;
  signal divider   : natural range 0 to MDC_HALF - 1 := 0;
  signal mdc_level : std_ulogic := '0';
  signal drive     : std_ulogic := '0';
  signal out_bit   : std_ulogic := '1';
  signal captured  : reg_data_t := (others => '0');
  signal ta_ok     : boolean := false;
begin
  -- Concurrent procedure call: re-evaluated whenever index changes.
  classify(index, region);

  mdc       <= mdc_level;
  mdio      <= out_bit when drive = '1' else 'Z';
  req_ready <= '0' when active else '1';

  run : process (clk) is
    variable keep_driving : boolean;
    variable last_bit     : boolean;
  begin
    if rising_edge(clk) then
      resp_valid <= '0';
      if rst = '1' then
        active    <= false;
        mdc_level <= '0';
        drive     <= '0';
        divider   <= 0;
      elsif not active then
        mdc_level <= '0';
        drive     <= '0';
        divider   <= 0;
        if req_valid = '1' then
          current <= req;
          frame   <= (0 to 31 => '1') & header_bits(req) & "10" & req.data;
          index   <= (others => '0');
          active  <= true;
          ta_ok   <= false;
          -- The first preamble bit is on the line before the first
          -- rising edge of MDC.
          drive   <= '1';
          out_bit <= '1';
        end if;
      elsif divider /= MDC_HALF - 1 then
        divider <= divider + 1;
      else
        divider   <= 0;
        mdc_level <= not mdc_level;
        if mdc_level = '1' then
          -- Falling edge: present the bit at index. Reads release the
          -- line from the turnaround on.
          with region select keep_driving :=
            true            when PREAMBLE | HEADER,
            current.write   when TURNAROUND | DATA,
            false           when NOWHERE;
          drive   <= '1' when keep_driving else '0';
          out_bit <= frame(to_integer(index));
        else
          -- Rising edge: sample, then advance.
          if not current.write then
            if index = 47 then
              ta_ok <= to_x01(mdio) = '0';
            elsif region = DATA then
              captured <= captured(14 downto 0) & to_x01(mdio);
            end if;
          end if;
          last_bit := index = 63;
          if last_bit then
            -- The line is released one clock later, once the PHY has
            -- sampled the last bit.
            active     <= false;
            resp_valid <= '1';
            resp_error <= '1' when not current.write and not ta_ok else '0';
            resp_data  <= captured(14 downto 0) & to_x01(mdio);
          else
            index <= index + 1;
          end if;
        end if;
      end if;
    end if;
  end process run;
end architecture rtl;

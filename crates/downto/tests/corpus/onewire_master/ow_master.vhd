-- 1-Wire master: reset with presence detection and byte transfers built
-- from time slots. Reading a byte is writing 0xFF and sampling the bus.
library ieee;
use ieee.std_logic_1164.all;
use work.ow_pkg.all;

entity ow_master is
  generic (
    CLOCKS_PER_US : positive := 50;
    SCALE         : positive := 8
  );
  port (
    clk       : in    std_ulogic;
    rst       : in    std_ulogic;
    do_reset  : in    std_ulogic;
    do_byte   : in    std_ulogic;
    tx_byte   : in    byte_t;
    busy      : out   std_ulogic;
    done      : out   std_ulogic;
    rx_byte   : out   byte_t;
    presence  : out   std_ulogic;
    dq        : inout std_logic
  );
end entity ow_master;

architecture rtl of ow_master is
  constant T : slot_times_t := in_cycles(STANDARD, CLOCKS_PER_US, SCALE);

  type state_t is (IDLE, RESET_SLOT, BIT_SLOT, FINISH);
  signal state   : state_t := IDLE;
  signal elapsed : natural range 0 to T.reset_total + 1 := 0;
  signal shreg   : byte_t := (others => '1');
  signal count   : natural range 0 to 7 := 0;
  signal pull    : std_ulogic := '0';
  signal bit_out : std_ulogic := '1';  -- bit of the current slot
begin
  assert T.write1_low > 0 and T.sample > T.write1_low and T.write0_low < T.slot
    report "slot timing collapses at this clock rate and scale" severity failure;

  dq   <= '0' when pull = '1' else 'Z';
  busy <= '0' when state = IDLE else '1';

  slots : process (clk) is
    variable low_time : natural;
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        state <= IDLE;
        pull  <= '0';
      else
        case state is
          when IDLE =>
            elapsed <= 0;
            if do_reset = '1' then
              state <= RESET_SLOT;
            elsif do_byte = '1' then
              shreg   <= tx_byte;
              bit_out <= tx_byte(0);
              count <= 0;
              state <= BIT_SLOT;
            end if;

          when RESET_SLOT =>
            elapsed <= elapsed + 1;
            pull    <= '1' when elapsed < T.reset_low else '0';
            if elapsed = T.presence_sample then
              presence <= not to_x01(dq);
            end if;
            if elapsed = T.reset_total then
              state <= FINISH;
            end if;

          when BIT_SLOT =>
            low_time := T.write1_low when bit_out = '1' else T.write0_low;
            elapsed  <= elapsed + 1;
            pull     <= '1' when elapsed < low_time else '0';
            if elapsed = T.sample then
              -- Bits arrive least significant first.
              shreg <= to_x01(dq) & shreg(7 downto 1);
            end if;
            if elapsed = T.slot then
              elapsed <= 0;
              bit_out <= shreg(0);
              if count = 7 then
                state <= FINISH;
              else
                count <= count + 1;
              end if;
            end if;

          when FINISH =>
            pull    <= '0';
            done    <= '1';
            rx_byte <= shreg;
            state   <= IDLE;
        end case;
      end if;
    end if;
  end process slots;
end architecture rtl;

-- Baud-rate detector, receiver and transmitter whose bit period is a
-- run-time divisor in clock cycles.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library uart_lib;
use uart_lib.uart_pkg.all;

entity autobaud is
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    rx      : in  std_ulogic;  -- synchronised
    divisor : out divisor_t;
    locked  : out std_ulogic
  );
end entity autobaud;

architecture rtl of autobaud is
  type state_t is (WAIT_IDLE, WAIT_START, MEASURE, WAIT_STOP, DONE);
  signal state   : state_t := WAIT_IDLE;
  signal prev    : std_ulogic := '1';
  signal span    : natural range 0 to 8 * divisor_t'high := 0;
  signal edges   : natural range 0 to SYNC_EDGES := 0;
  signal measured: divisor_t := 0;
begin
  divisor <= measured;
  locked  <= '1' when state = DONE else '0';

  measure_proc : process (clk) is
    variable fell : boolean;
  begin
    if rising_edge(clk) then
      prev <= rx;
      fell := prev = '1' and rx = '0';
      if rst = '1' then
        state <= WAIT_IDLE;
        span  <= 0;
      else
        case state is
          when WAIT_IDLE =>
            -- At least a few cycles of idle line before the sync character.
            span <= span + 1 when rx = '1' else 0;
            if span = 16 then
              state <= WAIT_START;
            end if;
          when WAIT_START =>
            if fell then
              state <= MEASURE;
              span  <= 1;
              edges <= 1;
            end if;
          when MEASURE =>
            span <= span + 1;
            if fell then
              edges <= edges + 1;
              if edges + 1 = SYNC_EDGES then
                measured <= (span + 4) / 8;
                state    <= WAIT_STOP;
                span     <= 0;
              end if;
            end if;
          when WAIT_STOP =>
            -- Lock once the line has been high for a whole bit: the stop
            -- bit, after the last data bit and any parity bit.
            span <= span + 1 when rx = '1' else 0;
            if span = measured then
              state <= DONE;
            end if;
          when DONE =>
            null;
        end case;
      end if;
    end if;
  end process measure_proc;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library uart_lib;
use uart_lib.uart_pkg.all;

entity uart_rx is
  generic (
    PARITY : parity_t := PARITY_NONE
  );
  port (
    clk          : in  std_ulogic;
    rst          : in  std_ulogic;
    enable       : in  std_ulogic;
    divisor      : in  divisor_t;
    rx           : in  std_ulogic;  -- synchronised
    data         : out byte_t;
    valid        : out std_ulogic;
    parity_error : out std_ulogic;
    frame_error  : out std_ulogic
  );
end entity uart_rx;

architecture rtl of uart_rx is
  constant BITS : positive := frame_bits(PARITY);
  type state_t is (IDLE, START, SHIFT, STOP);
  signal state : state_t := IDLE;
  signal timer : divisor_t := 0;
  signal index : natural range 0 to BITS := 0;
  signal shreg : std_ulogic_vector(BITS - 1 downto 0) := (others => '0');

  function parity_ok(word : std_ulogic_vector(BITS - 1 downto 0)) return boolean is
  begin
    if PARITY = PARITY_NONE then
      return true;
    end if;
    return word(word'high) = parity_of(word(7 downto 0), PARITY);
  end function parity_ok;
begin
  receive : process (clk) is
    variable word : std_ulogic_vector(BITS - 1 downto 0);
  begin
    if rising_edge(clk) then
      valid        <= '0';
      parity_error <= '0';
      frame_error  <= '0';
      if rst = '1' or enable = '0' then
        state <= IDLE;
      else
        case state is
          when IDLE =>
            if rx = '0' then
              state <= START;
              timer <= divisor / 2;
            end if;
          when START =>
            if timer /= 0 then
              timer <= timer - 1;
            elsif rx = '0' then
              state <= SHIFT;
              timer <= divisor - 1;
              index <= 0;
            else
              state <= IDLE;  -- glitch, not a start bit
            end if;
          when SHIFT =>
            if timer /= 0 then
              timer <= timer - 1;
            else
              word  := rx & shreg(BITS - 1 downto 1);
              shreg <= word;
              timer <= divisor - 1;
              if index = BITS - 1 then
                state <= STOP;
              else
                index <= index + 1;
              end if;
            end if;
          when STOP =>
            if timer /= 0 then
              timer <= timer - 1;
            else
              state <= IDLE;
              if rx = '0' then
                frame_error <= '1';
              elsif not parity_ok(shreg) then
                parity_error <= '1';
              else
                data  <= shreg(7 downto 0);
                valid <= '1';
              end if;
            end if;
        end case;
      end if;
    end if;
  end process receive;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;
library uart_lib;
use uart_lib.uart_pkg.all;

entity uart_tx is
  generic (
    PARITY : parity_t := PARITY_NONE
  );
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    divisor : in  divisor_t;
    data    : in  byte_t;
    start   : in  std_ulogic;
    busy    : out std_ulogic;
    tx      : out std_ulogic
  );
end entity uart_tx;

architecture rtl of uart_tx is
  -- Start bit, data, optional parity, stop bit; shifted out from bit 0.
  constant LENGTH : positive := frame_bits(PARITY) + 2;
  signal shreg  : std_ulogic_vector(LENGTH - 1 downto 0) := (others => '1');
  signal remain : natural range 0 to LENGTH := 0;
  signal timer  : divisor_t := 0;
begin
  tx   <= shreg(0);
  busy <= '1' when remain /= 0 else '0';

  transmit : process (clk) is
    variable frame : std_ulogic_vector(LENGTH - 1 downto 0);
  begin
    if rising_edge(clk) then
      if rst = '1' then
        shreg  <= (others => '1');
        remain <= 0;
      elsif remain = 0 then
        if start = '1' then
          frame := (others => '1');
          frame(8 downto 0) := data & '0';
          if PARITY /= PARITY_NONE then
            frame(9) := parity_of(data, PARITY);
          end if;
          shreg <= frame;
          remain <= LENGTH;
          timer  <= divisor - 1;
        end if;
      elsif timer /= 0 then
        timer <= timer - 1;
      else
        shreg  <= '1' & shreg(LENGTH - 1 downto 1);
        remain <= remain - 1;
        timer  <= divisor - 1;
      end if;
    end if;
  end process transmit;
end architecture rtl;

-- Behavioural I2C target: a small register file with an auto-incrementing
-- pointer, clock stretching after the address acknowledge, and repeated
-- start detection.
library i2c_lib;
context i2c_lib.i2c_context;

entity i2c_target_model is
  generic (
    ADDRESS   : natural range 0 to 127 := 16#2C#;
    REG_COUNT : positive := 16;
    STRETCH   : time := 150 ns
  );
  port (
    scl    : inout std_logic := 'Z';
    sda    : inout std_logic := 'Z';
    writes : out   natural := 0;
    reads  : out   natural := 0
  );
end entity i2c_target_model;

architecture behavioural of i2c_target_model is
begin
  target : process is
    type mem_t is array (0 to REG_COUNT - 1) of byte_t;

    function initial_contents return mem_t is
      variable result : mem_t;
    begin
      for i in result'range loop
        result(i) := std_ulogic_vector(to_unsigned((i * 29 + 7) mod 256, 8));
      end loop;
      return result;
    end function initial_contents;

    variable mem      : mem_t := initial_contents;
    variable ptr      : natural range 0 to REG_COUNT - 1 := 0;
    variable data     : byte_t;
    variable cond     : bus_cond_t;
    variable acked    : boolean;
    variable first    : boolean;
    variable n_writes : natural := 0;
    variable n_reads  : natural := 0;

    -- Receives eight bits, or reports a stop or repeated start that arrives
    -- in place of the first bit.
    procedure rx_byte(variable byte : out byte_t; variable c : out bus_cond_t) is
    begin
      for i in 7 downto 0 loop
        wait until rising_edge(scl);
        byte(i) := to_x01(sda);
        if i = 7 then
          wait until falling_edge(scl) or sda'event;
          if to_x01(scl) = '1' then
            c := COND_STOP when to_x01(sda) = '1' else COND_RESTART;
            return;
          end if;
        else
          wait until falling_edge(scl);
        end if;
      end loop;
      c := COND_DATA;
    end procedure rx_byte;

    procedure send_ack(constant stretch_clock : boolean := false) is
    begin
      sda <= '0';
      wait until falling_edge(scl);
      sda <= 'Z';
      if stretch_clock then
        scl <= '0';
        wait for STRETCH;
        scl <= 'Z';
      end if;
    end procedure send_ack;

    -- With hold_clock the target stretches the clock once the first bit is
    -- on the bus, so that SDA is stable when SCL is finally released.
    procedure tx_byte(constant byte       : in  byte_t;
                      variable ack        : out boolean;
                      constant hold_clock : in  boolean := false) is
    begin
      for i in byte'range loop
        sda <= '0' when byte(i) = '0' else 'Z';
        if hold_clock and i = byte'left then
          scl <= '0';
          wait for STRETCH;
          scl <= 'Z';
        end if;
        wait until falling_edge(scl);
      end loop;
      sda <= 'Z';
      wait until rising_edge(scl);
      ack := to_x01(sda) = '0';
      wait until falling_edge(scl);
    end procedure tx_byte;

    function to_ptr(byte : byte_t) return natural is
    begin
      return to_integer(unsigned(byte)) mod REG_COUNT;
    end function to_ptr;
  begin
    sda <= 'Z';
    scl <= 'Z';
    idle : loop
      wait until falling_edge(sda) and to_x01(scl) = '1';
      transaction : loop
        rx_byte(data, cond);
        case cond is
          when COND_STOP    => next idle;
          when COND_RESTART => next transaction;
          when COND_DATA    => null;
        end case;
        if unsigned(data(7 downto 1)) /= ADDRESS then
          -- Not addressed: stay silent until the next start condition.
          next idle;
        end if;
        send_ack(stretch_clock => data(0) = '0');
        if data(0) = '1' then
          first := true;
          send : loop
            tx_byte(mem(ptr), acked, hold_clock => first);
            first   := false;
            n_reads := n_reads + 1;
            reads   <= n_reads;
            ptr     := (ptr + 1) mod REG_COUNT;
            exit send when not acked;
          end loop send;
          rx_byte(data, cond);
          next transaction when cond = COND_RESTART;
          next idle;
        else
          first := true;
          receive : loop
            rx_byte(data, cond);
            case cond is
              when COND_STOP    => next idle;
              when COND_RESTART => next transaction;
              when COND_DATA    =>
                if first then
                  ptr   := to_ptr(data);
                  first := false;
                else
                  mem(ptr) := data;
                  n_writes := n_writes + 1;
                  writes   <= n_writes;
                  ptr      := (ptr + 1) mod REG_COUNT;
                end if;
                send_ack;
            end case;
          end loop receive;
        end if;
      end loop transaction;
    end loop idle;
  end process target;
end architecture behavioural;

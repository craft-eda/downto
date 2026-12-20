library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library zoo;
use zoo.zoo_types_pkg.all;

entity regfile is
  generic (
    REGS      : positive := 16;
    WIDTH     : positive := 16;
    READ_PORTS : positive := 2;
    CLOCK     : clock_rate := BOARD.clock
  );
  port (
    clk      : in  std_ulogic;
    we       : in  std_ulogic_vector(0 to 1);
    waddr    : in  word_vector(0 to 1)(7 downto 0);
    wdata    : in  word_vector(0 to 1)(WIDTH - 1 downto 0);
    raddr    : in  word_vector(0 to READ_PORTS - 1)(7 downto 0);
    rdata    : out word_vector(0 to READ_PORTS - 1)(WIDTH - 1 downto 0);
    conflict : out rlogic7
  );
end entity regfile;

architecture rtl of regfile is
  constant SETUP : time := period_of(CLOCK) / 4;
  subtype reg_t is std_ulogic_vector(WIDTH - 1 downto 0);
  type reg_array is array (0 to REGS - 1) of reg_t;
  signal storage : reg_array := (others => (others => '0'));
  signal port_conflict : rlogic7_vector(0 to 1);
begin
  assert REGS <= 2 ** 8 report "address field is 8 bits" severity failure;
  assert SETUP > trace_delay(BOARD.trace) report "board trace too long for clock" severity warning;

  write_ports : process (clk) is
    variable index : natural;
  begin
    if rising_edge(clk) then
      for p in we'range loop
        if we(p) = '1' then
          index := to_integer(unsigned(waddr(p))) mod REGS;
          storage(index) <= wdata(p);
        end if;
      end loop;
    end if;
  end process write_ports;

  read_gen : for r in 0 to READ_PORTS - 1 generate
    signal index : natural range 0 to REGS - 1;
  begin
    index <= to_integer(unsigned(raddr(r))) mod REGS;
    rdata(r) <= wdata(1) when we(1) = '1' and waddr(1) = raddr(r) else
                wdata(0) when we(0) = '1' and waddr(0) = raddr(r) else
                storage(index);
  end generate read_gen;

  monitor_gen : for p in 0 to 1 generate
    port_conflict(p) <= 'Z' when we(p) /= '1' else
                        '1' when we(1 - p) = '1' and waddr(0) = waddr(1) else
                        'W';
    conflict <= port_conflict(p);
  end generate monitor_gen;
end architecture rtl;

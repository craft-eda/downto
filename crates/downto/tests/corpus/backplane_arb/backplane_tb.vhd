library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.env.finish;
use work.backplane_pkg.all;

entity backplane_tb is
  generic (MASTERS : positive := 3);
end entity backplane_tb;

architecture sim of backplane_tb is
  constant PERIOD : time := 20 ns;

  signal clk     : std_ulogic := '0';
  signal rst     : std_ulogic := '1';
  signal req     : std_ulogic_vector(0 to MASTERS - 1) := (others => '0');
  signal wdata   : word_array(0 to MASTERS - 1);
  signal addr    : std_ulogic_vector(3 downto 0) := "0000";
  signal grant   : std_ulogic_vector(0 to MASTERS - 1);
  signal rdata   : std_ulogic_vector(7 downto 0);
  signal owner   : integer;
  signal target  : std_ulogic_vector(3 downto 0);
  signal phase   : bus_phase_t;
  signal aborted : std_ulogic;
  signal done    : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  pattern : for m in 0 to MASTERS - 1 generate
    wdata(m) <= 8UX"A0" when m = 0 else std_ulogic_vector(to_unsigned(16#50# + m, 8));
  end generate pattern;

  dut : entity work.backplane
    generic map (MASTERS => MASTERS)
    port map (clk => clk, rst => rst, req => req, wdata => wdata, addr => addr, grant => grant,
              rdata => rdata, owner => owner, target => target, phase => phase,
              aborted => aborted);

  stimulus : process is
    alias chassis_error is << signal @work.backplane_pkg.bus_error : std_ulogic >>;

    function expected_target(a : natural) return std_ulogic_vector is
    begin
      case a is
        when 0 to 3 => return "0001";
        when 4 to 7 => return "0010";
        when 8 | 10 => return "0100";
        when 9 | 11 | 13 | 15 => return "1000";
        when others => return "0000";
      end case;
    end function;

    procedure transfer(m : natural) is
    begin
      req(m) <= '1';
      wait until rising_edge(clk) and phase = DATA;
      req(m) <= '0';
      wait until phase = TURNAROUND;
      wait for 1 ns;
    end procedure;
  begin
    wait for 2 * PERIOD;
    rst <= '0';

    transfer(0);
    assert rdata = x"A0" report "master 0 data " & to_hstring(rdata) severity error;
    assert owner = 0 severity error;

    transfer(MASTERS - 1);
    assert owner = MASTERS - 1 severity error;
    if MASTERS > 1 then
      assert to_integer(unsigned(rdata)) = 16#50# + MASTERS - 1 report "master data " & to_hstring(rdata) severity error;
    end if;

    for a in 0 to 15 loop
      addr <= std_ulogic_vector(to_unsigned(a, addr'length));
      wait for 1 ns;
      assert target = expected_target(a)
        report "address " & integer'image(a) & " decoded to " & to_string(target) severity error;
    end loop;

    req <= (others => '1');
    chassis_error <= force '1';
    wait for PERIOD + 5 ns;
    assert aborted = '1' report "abort not signalled" severity error;
    assert phase = IDLE report "error did not idle the bus" severity error;
    chassis_error <= release;
    req <= (others => '0');
    wait for 2 * PERIOD;

    done <= true;
    finish;
  end process stimulus;
end architecture sim;

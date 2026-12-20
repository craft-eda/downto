library xbar_ctx;
context xbar_ctx.xbar_context;
use std.env.finish;

entity xbar_tb is
  generic (ARB_NAME : string := "round_robin");
end entity xbar_tb;

architecture sim of xbar_tb is
  constant N      : positive := 4;
  constant PERIOD : time := 10 ns;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal in_valid  : std_ulogic_vector(N - 1 downto 0) := (others => '0');
  signal in_flits  : flit_array(0 to N - 1) := (others => IDLE_FLIT);
  signal in_ready  : std_ulogic_vector(N - 1 downto 0);
  signal out_ready : std_ulogic_vector(N - 1 downto 0) := (others => '0');
  signal out_valid : std_ulogic_vector(N - 1 downto 0);
  signal out_flits : flit_array(0 to N - 1);
  signal done      : boolean := false;
begin
  clk <= not clk after PERIOD / 2 when not done;

  dut : configuration work.xbar_prod
    generic map (INPUTS => N, OUTPUTS => N, DEPTH => 4, ARB_NAME => ARB_NAME)
    port map (
      clk => clk, rst => rst, in_valid => in_valid, in_flits => in_flits, in_ready => in_ready,
      out_ready => out_ready, out_valid => out_valid, out_flits => out_flits
    );

  sources : for i in 0 to N - 1 generate
    send : process is
    begin
      wait until rst = '0';
      for k in 0 to 2 loop
        in_flits(i) <= (dest => (i + k) mod 2, payload => std_ulogic_vector(to_unsigned(16 * i + k, 16)));
        in_valid(i) <= '1';
        wait until rising_edge(clk) and in_ready(i) = '1';
        in_valid(i) <= '0';
        wait until rising_edge(clk);
      end loop;
      wait;
    end process send;
  end generate sources;

  check : process is
    variable seen : natural := 0;
  begin
    report "port ids 0 to " & integer'image(port_id'high) & " of "
      & integer'image(port_id'base'high);
    wait for 3 * PERIOD;
    rst <= '0';
    wait for 20 * PERIOD;
    out_ready <= (others => '1');
    while seen < 3 * N loop
      wait until rising_edge(clk);
      for o in 0 to N - 1 loop
        if out_valid(o) = '1' then
          assert out_flits(o).dest = o
            report "flit for " & integer'image(out_flits(o).dest) & " left port " & integer'image(o)
            severity error;
          seen := seen + 1;
        end if;
      end loop;
      assert now < 200 * PERIOD report "flits lost: saw " & integer'image(seen) severity failure;
    end loop;
    done <= true;
    finish;
  end process check;
end architecture sim;

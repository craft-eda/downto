-- Two PHY models share the management bus. A list of operations with
-- expected read data and error flags runs through the master.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.mdio_pkg.all;

entity mdio_master_tb is
  generic (
    MDC_HALF : positive := 4;
    PHY_A    : phy_addr_t := 1;
    PHY_B    : phy_addr_t := 9
  );
end entity mdio_master_tb;

architecture sim of mdio_master_tb is
  constant CLK_PERIOD : time := 10 ns;
  constant ID_A : std_ulogic_vector(31 downto 0) := x"0022_1622";
  constant ID_B : std_ulogic_vector(31 downto 0) := x"0141_0DD1";
  constant NO_PHY : phy_addr_t := 30;

  type step_t is record
    req    : request_t;
    expect : reg_data_t;  -- '-' bits are not checked
    error  : std_ulogic;
  end record step_t;
  type steps_t is array (natural range <>) of step_t;

  function rd(phy : phy_addr_t; reg : reg_addr_t; expect : reg_data_t;
              error : std_ulogic := '0') return step_t is
  begin
    return (req => (write => false, phy => phy, reg => reg, data => x"0000"),
            expect => expect, error => error);
  end function rd;

  function wr(phy : phy_addr_t; reg : reg_addr_t; data : reg_data_t) return step_t is
  begin
    return ((true, phy, reg, data), (others => '-'), '0');
  end function wr;

  constant STEPS : steps_t := (
    rd(PHY_A, REG_ID1, ID_A(31 downto 16)),
    rd(PHY_A, REG_ID2, ID_A(15 downto 0)),
    rd(PHY_B, REG_ID2, ID_B(15 downto 0)),
    rd(PHY_A, REG_STATUS, "-------------1--"),
    rd(PHY_B, REG_STATUS, "-------------0--"),
    wr(PHY_A, 16, x"BEEF"),
    wr(PHY_B, 16, x"0FF0"),
    rd(PHY_A, 16, x"BEEF"),
    rd(PHY_B, 16, x"0FF0"),
    -- Read-only registers ignore writes.
    wr(PHY_A, REG_ID1, x"FFFF"),
    rd(PHY_A, REG_ID1, ID_A(31 downto 16)),
    -- Nobody answers: turnaround is not driven low and the data is all ones.
    rd(NO_PHY, REG_ID1, x"FFFF", error => '1'),
    -- Control register reset restores the defaults.
    wr(PHY_A, REG_CONTROL, x"8000"),
    rd(PHY_A, 16, x"0000"),
    rd(PHY_A, REG_CONTROL, x"1140"),
    rd(PHY_B, 16, x"0FF0")
  );

  signal clk        : std_ulogic := '0';
  signal rst        : std_ulogic := '1';
  signal running    : boolean := true;
  signal req        : request_t := (false, 0, 0, x"0000");
  signal req_valid  : std_ulogic := '0';
  signal req_ready  : std_ulogic;
  signal resp_data  : reg_data_t;
  signal resp_valid : std_ulogic;
  signal resp_error : std_ulogic;
  signal mdc        : std_ulogic;
  signal mdio       : std_logic;
  signal frames_a   : natural;
  signal frames_b   : natural;
begin
  clk  <= not clk after CLK_PERIOD / 2 when running;
  rst  <= '0' after 4 * CLK_PERIOD;
  mdio <= 'H';

  master : entity work.mdio_master
    generic map (MDC_HALF => MDC_HALF)
    port map (clk => clk, rst => rst, req => req, req_valid => req_valid,
              req_ready => req_ready, resp_data => resp_data, resp_valid => resp_valid,
              resp_error => resp_error, mdc => mdc, mdio => mdio);

  phy_a_inst : entity work.mdio_phy_model
    generic map (PHY_ADDR => PHY_A, PHY_ID => ID_A, LINK_UP => true)
    port map (mdc => mdc, mdio => mdio, frames => frames_a);

  phy_b_inst : entity work.mdio_phy_model
    generic map (PHY_ADDR => PHY_B, PHY_ID => ID_B, LINK_UP => false)
    port map (mdc => mdc, mdio => mdio, frames => frames_b);

  -- No two drivers may fight over the line when it is sampled.
  contention : postponed process (mdc) is
  begin
    if mdc = '1' and mdc'last_value = '0' then
      assert mdio /= 'X' report "MDIO contention" severity failure;
    end if;
  end process contention;

  station : process is
    variable step : step_t;
  begin
    wait until rst = '0';
    wait until rising_edge(clk);
    for i in STEPS'range loop
      step      := STEPS(i);
      req       <= step.req;
      req_valid <= '1';
      wait until rising_edge(clk) and req_ready = '1';
      req_valid <= '0';
      wait until rising_edge(clk) and resp_valid = '1';
      assert resp_error = step.error
        report "step " & integer'image(i) & ": error flag " & std_ulogic'image(resp_error)
        severity failure;
      if not step.req.write then
        assert std_match(resp_data, step.expect)
          report "step " & integer'image(i) & ": read " & to_hstring(resp_data)
                 & " from PHY " & integer'image(step.req.phy) & " register "
                 & integer'image(step.req.reg) & ", expected " & to_string(step.expect)
          severity failure;
      end if;
    end loop;
    assert frames_a = STEPS'length and frames_b = STEPS'length
      report "PHYs decoded " & integer'image(frames_a) & " and " & integer'image(frames_b)
             & " frames" severity failure;
    report "mdio_master: PASS";
    running <= false;
    std.env.finish;
  end process station;
end architecture sim;

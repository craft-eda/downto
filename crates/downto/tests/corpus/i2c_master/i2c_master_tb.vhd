-- Drives a scripted sequence of I2C transfers through the master against
-- the behavioural target and checks data, acknowledges and bus conditions.
library i2c_lib;
context i2c_lib.i2c_context;

entity i2c_master_tb is
  generic (
    QUARTER : positive := 4;
    STRETCH : time     := 150 ns
  );
end entity i2c_master_tb;

architecture sim of i2c_master_tb is
  constant CLK_PERIOD : time    := 10 ns;
  constant SETUP      : time    := QUARTER * CLK_PERIOD / 2;
  constant TARGET_ADDR     : natural := 16#2C#;

  type step_t is record
    req        : i2c_request_t;
    check_data : boolean;
    expect     : byte_t;
    expect_ack : std_ulogic;
  end record step_t;
  type script_t is array (positive range <>) of step_t;

  -- Data the target holds at register i before any write.
  function preset(i : natural) return byte_t is
  begin
    return std_ulogic_vector(to_unsigned((i * 29 + 7) mod 256, 8));
  end function preset;

  function wr(byte : byte_t; ack : std_ulogic := '0') return step_t is
  begin
    return (req        => (cmd => CMD_WRITE, data => byte, ack => '1'),
            check_data => false,
            expect     => (others => '-'),
            expect_ack => ack);
  end function wr;

  function rd(byte : byte_t; last : boolean) return step_t is
    variable ack : std_ulogic;
  begin
    ack := '1' when last else '0';
    return (req => (CMD_READ, x"00", ack), check_data => true, expect => byte, expect_ack => ack);
  end function rd;

  constant START_STEP : step_t := ((CMD_START, x"00", '1'), false, (others => '-'), '-');
  constant STOP_STEP  : step_t := (req        => (cmd => CMD_STOP, data => (others => '0'), ack => '1'),
                                   check_data => false,
                                   expect     => (others => '-'),
                                   expect_ack => '-');

  constant SCRIPT : script_t := (
    -- Write three registers starting at 2.
    START_STEP,
    wr(address_byte(TARGET_ADDR, false)),
    wr(x"02"),
    wr(x"A5"), wr(x"5A"), wr(x"3C"),
    STOP_STEP,
    -- Set the pointer to 1, then read four registers through a repeated start.
    START_STEP,
    wr(address_byte(TARGET_ADDR, false)),
    wr(x"01"),
    START_STEP,
    wr(address_byte(TARGET_ADDR, true)),
    rd(preset(1), false), rd(x"A5", false), rd(x"5A", false), rd(x"3C", true),
    STOP_STEP,
    -- Nobody answers another address.
    START_STEP,
    wr(address_byte(TARGET_ADDR + 1, false), ack => '1'),
    STOP_STEP,
    -- The pointer wraps around the end of the register file.
    START_STEP,
    wr(address_byte(TARGET_ADDR, false)),
    wr(x"0F"),
    wr(x"E1"), wr(x"E2"),
    START_STEP,
    wr(address_byte(TARGET_ADDR, true)),
    rd(preset(1), true),
    STOP_STEP
  );

  function count_steps(steps : script_t; cmd : i2c_cmd_t) return natural is
    variable n : natural := 0;
  begin
    for i in steps'range loop
      if steps(i).req.cmd = cmd then
        n := n + 1;
      end if;
    end loop;
    return n;
  end function count_steps;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal running   : boolean    := true;
  signal cmd_valid : std_ulogic := '0';
  signal cmd       : i2c_cmd_t  := CMD_IDLE;
  signal cmd_data  : byte_t     := (others => '0');
  signal cmd_ack   : std_ulogic := '1';
  signal busy      : std_ulogic;
  signal done      : std_ulogic;
  signal rx_data   : byte_t;
  signal rx_ack    : std_ulogic;
  signal scl, sda  : std_logic;
  signal writes    : natural;
  signal reads     : natural;
  signal starts    : natural := 0;
  signal stops     : natural := 0;

  procedure run_step(signal valid    : out std_ulogic;
                     signal c        : out i2c_cmd_t;
                     signal d        : out byte_t;
                     signal a        : out std_ulogic;
                     signal clock    : in  std_ulogic;
                     signal finished : in  std_ulogic;
                     constant req    : in  i2c_request_t) is
  begin
    c     <= req.cmd;
    d     <= req.data;
    a     <= req.ack;
    valid <= '1';
    wait until rising_edge(clock);
    valid <= '0';
    wait until rising_edge(clock) and finished = '1';
  end procedure run_step;
begin
  clk <= not clk after CLK_PERIOD / 2 when running else '0';

  -- Pull-up resistors.
  scl <= 'H';
  sda <= 'H';

  dut : entity i2c_lib.i2c_master
    generic map (QUARTER => QUARTER)
    port map (
      clk => clk, rst => rst, cmd_valid => cmd_valid, cmd => cmd, cmd_data => cmd_data,
      cmd_ack => cmd_ack, busy => busy, done => done, rx_data => rx_data, rx_ack => rx_ack,
      scl => scl, sda => sda);

  target : entity i2c_lib.i2c_target_model
    generic map (ADDRESS => TARGET_ADDR, REG_COUNT => 16, STRETCH => STRETCH)
    port map (scl => scl, sda => sda, writes => writes, reads => reads);

  -- Data must be stable for half a bit slot before SCL rises.
  setup_check : process (scl) is
  begin
    if rising_edge(scl) then
      assert sda'stable(SETUP)
        report "SDA changed " & time'image(sda'last_event) & " before SCL rose"
        severity failure;
    end if;
  end process setup_check;

  -- Counts start and stop conditions once every delta of a time step settled.
  -- A postponed process may not cause a delta cycle, so the counts lag by 1 ns.
  conditions : postponed process (sda) is
  begin
    if to_x01(scl) = '1' then
      if to_x01(sda) = '0' and to_x01(sda'last_value) = '1' then
        starts <= starts + 1 after 1 ns;
      elsif to_x01(sda) = '1' and to_x01(sda'last_value) = '0' then
        stops <= stops + 1 after 1 ns;
      end if;
    end if;
  end process conditions;

  stimulus : process is
    variable step : step_t;
  begin
    wait for 3 * CLK_PERIOD;
    wait until rising_edge(clk);
    rst <= '0';
    for i in SCRIPT'range loop
      step := SCRIPT(i);
      run_step(valid => cmd_valid, c => cmd, d => cmd_data, a => cmd_ack,
               clock => clk, finished => done, req => step.req);
      if is_transfer(step.req.cmd) then
        assert rx_ack = step.expect_ack
          report "step " & integer'image(i) & " (" & cmd_name(step.req.cmd) & "): acknowledge "
                 & std_ulogic'image(rx_ack) & ", expected " & std_ulogic'image(step.expect_ack)
          severity failure;
      end if;
      if step.check_data then
        assert rx_data = step.expect
          report "step " & integer'image(i) & ": read " & to_hstring(rx_data)
                 & ", expected " & to_hstring(step.expect)
          severity failure;
      end if;
    end loop;
    wait for 4 * QUARTER * CLK_PERIOD;
    assert starts = count_steps(SCRIPT, CMD_START)
      report "saw " & integer'image(starts) & " start conditions" severity failure;
    assert stops = count_steps(SCRIPT, CMD_STOP)
      report "saw " & integer'image(stops) & " stop conditions" severity failure;
    assert writes = 5 report "target saw " & integer'image(writes) & " writes" severity failure;
    assert reads = 5 report "target saw " & integer'image(reads) & " reads" severity failure;
    report "i2c_master: PASS";
    running <= false;
    std.env.finish;
  end process stimulus;
end architecture sim;

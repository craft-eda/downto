entity char_dump is
end entity char_dump;

architecture sim of char_dump is
  type char_file is file of character;
  file dump : char_file open write_mode is "dump.bin";
  constant BANNER : string := "BOOT";
begin
  emit : process is
    variable checksum : natural := 0;
  begin
    for i in BANNER'range loop
      write(dump, BANNER(i));
      checksum := checksum + character'pos(BANNER(i));
    end loop;
    write(dump, checksum);
    file_close(dump);
    wait;
  end process emit;
end architecture sim;

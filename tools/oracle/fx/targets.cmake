find_program(FX_ORACLE_CARGO cargo REQUIRED)
if(CMAKE_SIZEOF_VOID_P EQUAL 8)
    set(fx_arch x86_64)
else()
    set(fx_arch i686)
endif()
if(MSVC)
    set(fx_target "${fx_arch}-pc-windows-msvc")
else()
    set(fx_target "${fx_arch}-pc-windows-gnu")
endif()
set(fx_target_dir "${CMAKE_CURRENT_BINARY_DIR}/fx-target")
set(fx_bin_dir "${CMAKE_CURRENT_BINARY_DIR}")
if(CMAKE_CONFIGURATION_TYPES)
    string(APPEND fx_bin_dir "/$<CONFIG>")
endif()
foreach(tool IN ITEMS fx_reflect mme_passplan)
    add_custom_target(${tool} ALL
        COMMAND "${FX_ORACLE_CARGO}" build --locked --release --bin "${tool}"
            --manifest-path "${CMAKE_CURRENT_LIST_DIR}/Cargo.toml"
            --target "${fx_target}" --target-dir "${fx_target_dir}"
        COMMAND "${CMAKE_COMMAND}" -E make_directory "${fx_bin_dir}"
        COMMAND "${CMAKE_COMMAND}" -E copy_if_different
            "${fx_target_dir}/${fx_target}/release/${tool}.exe" "${fx_bin_dir}/${tool}.exe"
        VERBATIM)
endforeach()

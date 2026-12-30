# Builds the app with its extensions, and the tests. Use scripts/build.sh, which
# also packs the result.
cmake_minimum_required(VERSION 3.20)

set(CMAKE_OSX_DEPLOYMENT_TARGET 10.15 CACHE STRING "")
set(CMAKE_OSX_ARCHITECTURES "arm64;x86_64" CACHE STRING "")
if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release CACHE STRING "" FORCE)
endif()
project(MarkdownQuickLook VERSION 1.1.0 LANGUAGES C OBJCXX)

option(MDQ_DIAGNOSTICS "The preview extension logs what it shows. Only for tests." OFF)

set(CMAKE_OBJCXX_STANDARD 17)
set(CMAKE_OBJCXX_STANDARD_REQUIRED ON)
set(CMAKE_OBJCXX_VISIBILITY_PRESET hidden)
add_link_options(LINKER:-no_warn_duplicate_libraries)
# No path of the build machine may end up in the binaries.
add_compile_options("-ffile-prefix-map=${CMAKE_SOURCE_DIR}/=" -Wall -Wextra -Wno-unused-parameter "$<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>")

# The Rust core, one library per architecture, then joined.
find_program(CARGO cargo REQUIRED)
file(GLOB rust_sources CONFIGURE_DEPENDS core/src/*)
set(slices)
foreach(arch ${CMAKE_OSX_ARCHITECTURES})
  string(REPLACE arm64 aarch64 rust_arch ${arch})
  set(minimum ${CMAKE_OSX_DEPLOYMENT_TARGET})
  if(arch STREQUAL arm64)
    set(minimum 11.0)
  endif()
  set(slice ${CMAKE_BINARY_DIR}/cargo/${rust_arch}-apple-darwin/release/libmarkdown_core.a)
  list(APPEND slices ${slice})
  add_custom_command(
    OUTPUT ${slice}
    COMMAND ${CMAKE_COMMAND} -E env MACOSX_DEPLOYMENT_TARGET=${minimum} CARGO=${CARGO}
            ${CMAKE_SOURCE_DIR}/scripts/build-core.sh ${rust_arch}-apple-darwin ${CMAKE_BINARY_DIR}/cargo
    DEPENDS ${rust_sources} core/Cargo.toml core/Cargo.lock scripts/build-core.sh
    VERBATIM)
endforeach()
set(core_library ${CMAKE_BINARY_DIR}/libmarkdown_core.a)
add_custom_command(OUTPUT ${core_library} COMMAND lipo -create ${slices} -output ${core_library} DEPENDS ${slices} VERBATIM)
add_custom_target(core_build DEPENDS ${core_library})
# The app and both extensions share this library.
file(WRITE ${CMAKE_BINARY_DIR}/empty.c "")
set(exports ${CMAKE_SOURCE_DIR}/core/include/markdown_core.exports)
add_library(core SHARED ${CMAKE_BINARY_DIR}/empty.c)
add_dependencies(core core_build)
set_target_properties(core PROPERTIES OUTPUT_NAME MarkdownCore INSTALL_NAME_DIR "@rpath" BUILD_WITH_INSTALL_NAME_DIR ON
                      LINK_DEPENDS "${exports};${core_library}")
target_include_directories(core PUBLIC core/include)
target_link_libraries(core PRIVATE ${core_library})
target_link_options(core PRIVATE "LINKER:-exported_symbols_list,${exports}" LINKER:-dead_strip)

add_library(shared STATIC mac/shared/MDQPageView.mm mac/shared/MDQThumbnail.mm)
target_include_directories(shared PUBLIC mac/shared)
target_link_libraries(shared PUBLIC core "-framework Cocoa" "-framework WebKit")
target_compile_options(shared PRIVATE -fapplication-extension)
if(MDQ_DIAGNOSTICS)
  target_compile_definitions(shared PRIVATE MDQ_DIAGNOSTICS)
endif()

# Bundles
find_package(Python3 REQUIRED COMPONENTS Interpreter)
execute_process(COMMAND ${Python3_EXECUTABLE} ${CMAKE_SOURCE_DIR}/scripts/make-plists.py ${PROJECT_VERSION} ${CMAKE_BINARY_DIR}
                COMMAND_ERROR_IS_FATAL ANY)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS scripts/make-plists.py)

function(add_extension name source)
  add_executable(${name} MACOSX_BUNDLE ${source})
  set_target_properties(${name} PROPERTIES BUNDLE_EXTENSION appex BUILD_RPATH "@executable_path/../../../../Frameworks" MACOSX_BUNDLE_INFO_PLIST ${CMAKE_BINARY_DIR}/${name}-Info.plist)
  target_compile_options(${name} PRIVATE -fapplication-extension)
  target_link_options(${name} PRIVATE -fapplication-extension "LINKER:-e,_NSExtensionMain" LINKER:-dead_strip)
  target_link_libraries(${name} PRIVATE shared ${ARGN})
endfunction()
add_extension(Preview mac/preview/PreviewViewController.mm "-framework Quartz")
add_extension(Thumbnail mac/thumbnail/ThumbnailProvider.mm "-framework QuickLookThumbnailing")

set(icon packaging/icon/AppIcon.icns)
set_source_files_properties(${icon} PROPERTIES MACOSX_PACKAGE_LOCATION Resources)
add_executable(MarkdownQuickLook MACOSX_BUNDLE mac/app/main.mm mac/app/SearchBar.mm ${icon})
set_target_properties(MarkdownQuickLook PROPERTIES BUILD_RPATH "@executable_path/../Frameworks" MACOSX_BUNDLE_INFO_PLIST ${CMAKE_BINARY_DIR}/App-Info.plist)
target_link_libraries(MarkdownQuickLook PRIVATE shared)
target_link_options(MarkdownQuickLook PRIVATE LINKER:-dead_strip)

# Tests and tools
enable_testing()
add_executable(snapshot tests/snapshot.mm)
target_link_libraries(snapshot PRIVATE shared)
add_executable(page-test tests/page_test.mm)
target_link_libraries(page-test PRIVATE shared)
add_executable(search-test tests/search_test.mm mac/app/SearchBar.mm)
target_include_directories(search-test PRIVATE mac/app)
target_link_libraries(search-test PRIVATE shared)
add_executable(quicklook-host tests/quicklook_host.mm)
target_link_libraries(quicklook-host PRIVATE "-framework Cocoa" "-framework Quartz" "-framework QuickLookThumbnailing")
target_compile_options(quicklook-host PRIVATE -Wno-deprecated-declarations)
add_test(NAME page COMMAND page-test ${CMAKE_SOURCE_DIR}/tests/samples)
set_tests_properties(page PROPERTIES TIMEOUT 120)
add_test(NAME search COMMAND search-test)
add_test(NAME search-old COMMAND search-test --old)
set_tests_properties(search search-old PROPERTIES TIMEOUT 120)
add_test(NAME scripts COMMAND ${CMAKE_SOURCE_DIR}/tests/scripts_test.sh ${CMAKE_BINARY_DIR})
set_tests_properties(scripts PROPERTIES TIMEOUT 120)

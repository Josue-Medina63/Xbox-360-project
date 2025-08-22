cmake_minimum_required(VERSION 3.16)
project(Aurora360Tracer)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

# Set build type
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release)
endif()

# Compiler flags
set(CMAKE_CXX_FLAGS_DEBUG "-g -O0 -DDEBUG -fsanitize=address")
set(CMAKE_CXX_FLAGS_RELEASE "-O3 -DNDEBUG -march=native")
set(CMAKE_CXX_FLAGS_RELWITHDEBINFO "-O2 -g -DNDEBUG")

# Find required packages
find_package(Threads REQUIRED)
find_package(ZLIB REQUIRED)

# Include directories
include_directories(${CMAKE_CURRENT_SOURCE_DIR})

# Source files
set(TRACER_SOURCES
    syscall_tracer.cpp
)

# Create the tracer library
add_library(aurora360_tracer STATIC ${TRACER_SOURCES})

# Set library properties
set_target_properties(aurora360_tracer PROPERTIES
    CXX_STANDARD 17
    CXX_STANDARD_REQUIRED ON
    POSITION_INDEPENDENT_CODE ON
)

# Link libraries
target_link_libraries(aurora360_tracer
    Threads::Threads
    ZLIB::ZLIB
)

# Compiler-specific flags
if(CMAKE_CXX_COMPILER_ID MATCHES "GNU|Clang")
    target_compile_options(aurora360_tracer PRIVATE
        -Wall
        -Wextra
        -Wpedantic
        -Werror
        -fPIC
    )
elseif(CMAKE_CXX_COMPILER_ID MATCHES "MSVC")
    target_compile_options(aurora360_tracer PRIVATE
        /W4
        /WX
        /MP
    )
endif()

# Create test executable
add_executable(tracer_test
    tracer_test.cpp
)

target_link_libraries(tracer_test aurora360_tracer)

# Create example executable
add_executable(tracer_example
    tracer_example.cpp
)

target_link_libraries(tracer_example aurora360_tracer)

# Installation
install(TARGETS aurora360_tracer
    ARCHIVE DESTINATION lib
    LIBRARY DESTINATION lib
    RUNTIME DESTINATION bin
)

install(FILES syscall_tracer.hpp
    DESTINATION include/aurora360
)

# Testing
enable_testing()
add_test(NAME TracerTest COMMAND tracer_test)

# Documentation
find_package(Doxygen)
if(DOXYGEN_FOUND)
    set(DOXYGEN_IN ${CMAKE_CURRENT_SOURCE_DIR}/Doxyfile.in)
    set(DOXYGEN_OUT ${CMAKE_CURRENT_BINARY_DIR}/Doxyfile)
    
    configure_file(${DOXYGEN_IN} ${DOXYGEN_OUT} @ONLY)
    
    add_custom_target(docs ALL
        COMMAND ${DOXYGEN_EXECUTABLE} ${DOXYGEN_OUT}
        WORKING_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}
        COMMENT "Generating API documentation with Doxygen"
        VERBATIM
    )
endif()

# Package configuration
include(CMakePackageConfigHelpers)
write_basic_package_version_file(
    "${CMAKE_CURRENT_BINARY_DIR}/Aurora360TracerConfigVersion.cmake"
    VERSION 1.0.0
    COMPATIBILITY AnyNewerVersion
)

configure_package_config_file(
    "${CMAKE_CURRENT_SOURCE_DIR}/Aurora360TracerConfig.cmake.in"
    "${CMAKE_CURRENT_BINARY_DIR}/Aurora360TracerConfig.cmake"
    INSTALL_DESTINATION lib/cmake/Aurora360Tracer
)

install(FILES
    "${CMAKE_CURRENT_BINARY_DIR}/Aurora360TracerConfig.cmake"
    "${CMAKE_CURRENT_BINARY_DIR}/Aurora360TracerConfigVersion.cmake"
    DESTINATION lib/cmake/Aurora360Tracer
)

install(EXPORT Aurora360TracerTargets
    FILE Aurora360TracerTargets.cmake
    NAMESPACE Aurora360Tracer::
    DESTINATION lib/cmake/Aurora360Tracer
)

# Export targets
export(EXPORT Aurora360TracerTargets
    FILE "${CMAKE_CURRENT_BINARY_DIR}/Aurora360TracerTargets.cmake"
    NAMESPACE Aurora360Tracer::
) 
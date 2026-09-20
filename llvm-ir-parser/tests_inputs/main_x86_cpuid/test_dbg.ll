; ModuleID = 'main_x86_cpuid/test.c'
source_filename = "main_x86_cpuid/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !10 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !18, metadata !DIExpression()), !dbg !19
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !20, metadata !DIExpression()), !dbg !21
  call void @llvm.dbg.declare(metadata ptr %6, metadata !22, metadata !DIExpression()), !dbg !24
  store i64 0, ptr %6, align 8, !dbg !24
  call void @llvm.dbg.declare(metadata ptr %7, metadata !25, metadata !DIExpression()), !dbg !26
  store i64 0, ptr %7, align 8, !dbg !26
  %8 = call { i64, i64, i64, i64 } asm sideeffect "cpuid\0A", "={ax},={bx},={cx},={dx},0,~{dirflag},~{fpsr},~{flags}"(i64 2147483649) #2, !dbg !27, !srcloc !28
  %9 = extractvalue { i64, i64, i64, i64 } %8, 0, !dbg !27
  %10 = extractvalue { i64, i64, i64, i64 } %8, 1, !dbg !27
  %11 = extractvalue { i64, i64, i64, i64 } %8, 2, !dbg !27
  %12 = extractvalue { i64, i64, i64, i64 } %8, 3, !dbg !27
  store i64 %9, ptr %6, align 8, !dbg !27
  store i64 %10, ptr %6, align 8, !dbg !27
  store i64 %11, ptr %6, align 8, !dbg !27
  store i64 %12, ptr %7, align 8, !dbg !27
  %13 = load i64, ptr %7, align 8, !dbg !29
  %14 = and i64 %13, 536870912, !dbg !30
  %15 = icmp ne i64 %14, 0, !dbg !31
  %16 = zext i1 %15 to i32, !dbg !31
  ret i32 %16, !dbg !32
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nounwind }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_x86_cpuid/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "058eb56f2b43a68c4b8e73937d7f2e28")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 1, type: !11, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !17)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, !14}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !15, size: 64)
!15 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !16, size: 64)
!16 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!17 = !{}
!18 = !DILocalVariable(name: "argc", arg: 1, scope: !10, file: !1, line: 1, type: !13)
!19 = !DILocation(line: 1, column: 14, scope: !10)
!20 = !DILocalVariable(name: "argv", arg: 2, scope: !10, file: !1, line: 1, type: !14)
!21 = !DILocation(line: 1, column: 26, scope: !10)
!22 = !DILocalVariable(name: "dummy", scope: !10, file: !1, line: 2, type: !23)
!23 = !DIBasicType(name: "unsigned long", size: 64, encoding: DW_ATE_unsigned)
!24 = !DILocation(line: 2, column: 16, scope: !10)
!25 = !DILocalVariable(name: "info", scope: !10, file: !1, line: 3, type: !23)
!26 = !DILocation(line: 3, column: 16, scope: !10)
!27 = !DILocation(line: 6, column: 2, scope: !10)
!28 = !{i64 194}
!29 = !DILocation(line: 12, column: 10, scope: !10)
!30 = !DILocation(line: 12, column: 15, scope: !10)
!31 = !DILocation(line: 12, column: 28, scope: !10)
!32 = !DILocation(line: 12, column: 2, scope: !10)

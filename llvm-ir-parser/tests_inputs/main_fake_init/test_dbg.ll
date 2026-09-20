; ModuleID = 'main_fake_init/test.c'
source_filename = "main_fake_init/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@llvm_ir_jit_result = internal global i32 0, align 4, !dbg !0

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @fake_main(i32 noundef %0, ptr noundef %1) #0 !dbg !18 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  store i32 %0, ptr %3, align 4
  call void @llvm.dbg.declare(metadata ptr %3, metadata !22, metadata !DIExpression()), !dbg !23
  store ptr %1, ptr %4, align 8
  call void @llvm.dbg.declare(metadata ptr %4, metadata !24, metadata !DIExpression()), !dbg !25
  %5 = load i32, ptr %3, align 4, !dbg !26
  ret i32 %5, !dbg !27
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !28 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !29, metadata !DIExpression()), !dbg !30
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !31, metadata !DIExpression()), !dbg !32
  call void @llvm.dbg.declare(metadata ptr %6, metadata !33, metadata !DIExpression()), !dbg !34
  store i32 2, ptr %6, align 4, !dbg !34
  call void @llvm.dbg.declare(metadata ptr %7, metadata !35, metadata !DIExpression()), !dbg !36
  store ptr inttoptr (i64 3735927486 to ptr), ptr %7, align 8, !dbg !36
  %8 = load i32, ptr %6, align 4, !dbg !37
  %9 = load ptr, ptr %7, align 8, !dbg !38
  %10 = call i32 @fake_main(i32 noundef %8, ptr noundef %9), !dbg !39
  store i32 %10, ptr @llvm_ir_jit_result, align 4, !dbg !40
  %11 = load i32, ptr @llvm_ir_jit_result, align 4, !dbg !41
  ret i32 %11, !dbg !42
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!llvm.dbg.cu = !{!2}
!llvm.module.flags = !{!10, !11, !12, !13, !14, !15, !16}
!llvm.ident = !{!17}

!0 = !DIGlobalVariableExpression(var: !1, expr: !DIExpression())
!1 = distinct !DIGlobalVariable(name: "llvm_ir_jit_result", scope: !2, file: !3, line: 1, type: !9, isLocal: true, isDefinition: true)
!2 = distinct !DICompileUnit(language: DW_LANG_C11, file: !3, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, retainedTypes: !4, globals: !8, splitDebugInlining: false, nameTableKind: None)
!3 = !DIFile(filename: "main_fake_init/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "e769d11905d0fd5f127d0d62b9dd28c4")
!4 = !{!5}
!5 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !6, size: 64)
!6 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !7, size: 64)
!7 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!8 = !{!0}
!9 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!10 = !{i32 7, !"Dwarf Version", i32 5}
!11 = !{i32 2, !"Debug Info Version", i32 3}
!12 = !{i32 1, !"wchar_size", i32 4}
!13 = !{i32 8, !"PIC Level", i32 2}
!14 = !{i32 7, !"PIE Level", i32 2}
!15 = !{i32 7, !"uwtable", i32 2}
!16 = !{i32 7, !"frame-pointer", i32 2}
!17 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!18 = distinct !DISubprogram(name: "fake_main", scope: !3, file: !3, line: 3, type: !19, scopeLine: 3, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !21)
!19 = !DISubroutineType(types: !20)
!20 = !{!9, !9, !5}
!21 = !{}
!22 = !DILocalVariable(name: "fake_argc", arg: 1, scope: !18, file: !3, line: 3, type: !9)
!23 = !DILocation(line: 3, column: 20, scope: !18)
!24 = !DILocalVariable(name: "fake_argv", arg: 2, scope: !18, file: !3, line: 3, type: !5)
!25 = !DILocation(line: 3, column: 37, scope: !18)
!26 = !DILocation(line: 4, column: 9, scope: !18)
!27 = !DILocation(line: 4, column: 2, scope: !18)
!28 = distinct !DISubprogram(name: "main", scope: !3, file: !3, line: 7, type: !19, scopeLine: 8, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !2, retainedNodes: !21)
!29 = !DILocalVariable(name: "argc", arg: 1, scope: !28, file: !3, line: 7, type: !9)
!30 = !DILocation(line: 7, column: 15, scope: !28)
!31 = !DILocalVariable(name: "argv", arg: 2, scope: !28, file: !3, line: 7, type: !5)
!32 = !DILocation(line: 7, column: 27, scope: !28)
!33 = !DILocalVariable(name: "fake_argc", scope: !28, file: !3, line: 9, type: !9)
!34 = !DILocation(line: 9, column: 6, scope: !28)
!35 = !DILocalVariable(name: "fake_argv", scope: !28, file: !3, line: 10, type: !5)
!36 = !DILocation(line: 10, column: 9, scope: !28)
!37 = !DILocation(line: 11, column: 33, scope: !28)
!38 = !DILocation(line: 11, column: 44, scope: !28)
!39 = !DILocation(line: 11, column: 23, scope: !28)
!40 = !DILocation(line: 11, column: 21, scope: !28)
!41 = !DILocation(line: 12, column: 9, scope: !28)
!42 = !DILocation(line: 12, column: 2, scope: !28)

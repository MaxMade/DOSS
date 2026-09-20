; ModuleID = 'main_variadic_fn/test.c'
source_filename = "main_variadic_fn/test.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.__va_list_tag = type { i32, i32, ptr, ptr }

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @sum(i32 noundef %0, ...) #0 !dbg !10 {
  %2 = alloca i32, align 4
  %3 = alloca [1 x %struct.__va_list_tag], align 16
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store i32 %0, ptr %2, align 4
  call void @llvm.dbg.declare(metadata ptr %2, metadata !15, metadata !DIExpression()), !dbg !16
  call void @llvm.dbg.declare(metadata ptr %3, metadata !17, metadata !DIExpression()), !dbg !30
  %7 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !31
  call void @llvm.va_start(ptr %7), !dbg !31
  call void @llvm.dbg.declare(metadata ptr %4, metadata !32, metadata !DIExpression()), !dbg !33
  store i32 0, ptr %4, align 4, !dbg !33
  call void @llvm.dbg.declare(metadata ptr %5, metadata !34, metadata !DIExpression()), !dbg !36
  store i32 0, ptr %5, align 4, !dbg !36
  br label %8, !dbg !37

8:                                                ; preds = %32, %1
  %9 = load i32, ptr %5, align 4, !dbg !38
  %10 = load i32, ptr %2, align 4, !dbg !40
  %11 = icmp slt i32 %9, %10, !dbg !41
  br i1 %11, label %12, label %35, !dbg !42

12:                                               ; preds = %8
  call void @llvm.dbg.declare(metadata ptr %6, metadata !43, metadata !DIExpression()), !dbg !45
  %13 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !46
  %14 = getelementptr inbounds %struct.__va_list_tag, ptr %13, i32 0, i32 0, !dbg !46
  %15 = load i32, ptr %14, align 16, !dbg !46
  %16 = icmp ule i32 %15, 40, !dbg !46
  br i1 %16, label %17, label %22, !dbg !46

17:                                               ; preds = %12
  %18 = getelementptr inbounds %struct.__va_list_tag, ptr %13, i32 0, i32 3, !dbg !46
  %19 = load ptr, ptr %18, align 16, !dbg !46
  %20 = getelementptr i8, ptr %19, i32 %15, !dbg !46
  %21 = add i32 %15, 8, !dbg !46
  store i32 %21, ptr %14, align 16, !dbg !46
  br label %26, !dbg !46

22:                                               ; preds = %12
  %23 = getelementptr inbounds %struct.__va_list_tag, ptr %13, i32 0, i32 2, !dbg !46
  %24 = load ptr, ptr %23, align 8, !dbg !46
  %25 = getelementptr i8, ptr %24, i32 8, !dbg !46
  store ptr %25, ptr %23, align 8, !dbg !46
  br label %26, !dbg !46

26:                                               ; preds = %22, %17
  %27 = phi ptr [ %20, %17 ], [ %24, %22 ], !dbg !46
  %28 = load i32, ptr %27, align 4, !dbg !46
  store i32 %28, ptr %6, align 4, !dbg !45
  %29 = load i32, ptr %6, align 4, !dbg !47
  %30 = load i32, ptr %4, align 4, !dbg !48
  %31 = add nsw i32 %30, %29, !dbg !48
  store i32 %31, ptr %4, align 4, !dbg !48
  br label %32, !dbg !49

32:                                               ; preds = %26
  %33 = load i32, ptr %5, align 4, !dbg !50
  %34 = add nsw i32 %33, 1, !dbg !50
  store i32 %34, ptr %5, align 4, !dbg !50
  br label %8, !dbg !51, !llvm.loop !52

35:                                               ; preds = %8
  %36 = getelementptr inbounds [1 x %struct.__va_list_tag], ptr %3, i64 0, i64 0, !dbg !55
  call void @llvm.va_end(ptr %36), !dbg !55
  %37 = load i32, ptr %4, align 4, !dbg !56
  ret i32 %37, !dbg !57
}

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare void @llvm.dbg.declare(metadata, metadata, metadata) #1

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_start(ptr) #2

; Function Attrs: nocallback nofree nosync nounwind willreturn
declare void @llvm.va_end(ptr) #2

; Function Attrs: noinline nounwind optnone uwtable
define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 !dbg !58 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  call void @llvm.dbg.declare(metadata ptr %4, metadata !64, metadata !DIExpression()), !dbg !65
  store ptr %1, ptr %5, align 8
  call void @llvm.dbg.declare(metadata ptr %5, metadata !66, metadata !DIExpression()), !dbg !67
  %6 = call i32 (i32, ...) @sum(i32 noundef 8, i32 noundef 1, i32 noundef 2, i32 noundef 3, i32 noundef 4, i32 noundef 5, i32 noundef 6, i32 noundef 7, i32 noundef 8), !dbg !68
  ret i32 %6, !dbg !69
}

attributes #0 = { noinline nounwind optnone uwtable "frame-pointer"="all" "min-legal-vector-width"="0" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+cmov,+cx8,+fxsr,+x87,-3dnow,-3dnowa,-aes,-avx,-avx10.1-256,-avx10.1-512,-avx2,-avx512bf16,-avx512bitalg,-avx512bw,-avx512cd,-avx512dq,-avx512er,-avx512f,-avx512fp16,-avx512ifma,-avx512pf,-avx512vbmi,-avx512vbmi2,-avx512vl,-avx512vnni,-avx512vp2intersect,-avx512vpopcntdq,-avxifma,-avxneconvert,-avxvnni,-avxvnniint16,-avxvnniint8,-f16c,-fma,-fma4,-gfni,-kl,-mmx,-pclmul,-sha,-sha512,-sm3,-sm4,-sse,-sse2,-sse3,-sse4.1,-sse4.2,-sse4a,-ssse3,-vaes,-vpclmulqdq,-widekl,-xop" "tune-cpu"="generic" }
attributes #1 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #2 = { nocallback nofree nosync nounwind willreturn }

!llvm.dbg.cu = !{!0}
!llvm.module.flags = !{!2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}

!0 = distinct !DICompileUnit(language: DW_LANG_C11, file: !1, producer: "clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug, splitDebugInlining: false, nameTableKind: None)
!1 = !DIFile(filename: "main_variadic_fn/test.c", directory: ".", checksumkind: CSK_MD5, checksum: "e688df00a8edcae585831deca40c5e17")
!2 = !{i32 7, !"Dwarf Version", i32 5}
!3 = !{i32 2, !"Debug Info Version", i32 3}
!4 = !{i32 1, !"wchar_size", i32 4}
!5 = !{i32 8, !"PIC Level", i32 2}
!6 = !{i32 7, !"PIE Level", i32 2}
!7 = !{i32 7, !"uwtable", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 2}
!9 = !{!"clang version 18.1.6 (https://github.com/llvm/llvm-project.git 1118c2e05e67a36ed8ca250524525cdb66a55256)"}
!10 = distinct !DISubprogram(name: "sum", scope: !1, file: !1, line: 1, type: !11, scopeLine: 1, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!11 = !DISubroutineType(types: !12)
!12 = !{!13, !13, null}
!13 = !DIBasicType(name: "int", size: 32, encoding: DW_ATE_signed)
!14 = !{}
!15 = !DILocalVariable(name: "num_args", arg: 1, scope: !10, file: !1, line: 1, type: !13)
!16 = !DILocation(line: 1, column: 13, scope: !10)
!17 = !DILocalVariable(name: "vl", scope: !10, file: !1, line: 2, type: !18)
!18 = !DIDerivedType(tag: DW_TAG_typedef, name: "__builtin_va_list", file: !1, baseType: !19)
!19 = !DICompositeType(tag: DW_TAG_array_type, baseType: !20, size: 192, elements: !28)
!20 = distinct !DICompositeType(tag: DW_TAG_structure_type, name: "__va_list_tag", size: 192, elements: !21)
!21 = !{!22, !24, !25, !27}
!22 = !DIDerivedType(tag: DW_TAG_member, name: "gp_offset", scope: !20, file: !1, line: 2, baseType: !23, size: 32)
!23 = !DIBasicType(name: "unsigned int", size: 32, encoding: DW_ATE_unsigned)
!24 = !DIDerivedType(tag: DW_TAG_member, name: "fp_offset", scope: !20, file: !1, line: 2, baseType: !23, size: 32, offset: 32)
!25 = !DIDerivedType(tag: DW_TAG_member, name: "overflow_arg_area", scope: !20, file: !1, line: 2, baseType: !26, size: 64, offset: 64)
!26 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: null, size: 64)
!27 = !DIDerivedType(tag: DW_TAG_member, name: "reg_save_area", scope: !20, file: !1, line: 2, baseType: !26, size: 64, offset: 128)
!28 = !{!29}
!29 = !DISubrange(count: 1)
!30 = !DILocation(line: 2, column: 20, scope: !10)
!31 = !DILocation(line: 3, column: 2, scope: !10)
!32 = !DILocalVariable(name: "sum", scope: !10, file: !1, line: 5, type: !13)
!33 = !DILocation(line: 5, column: 6, scope: !10)
!34 = !DILocalVariable(name: "i", scope: !35, file: !1, line: 6, type: !13)
!35 = distinct !DILexicalBlock(scope: !10, file: !1, line: 6, column: 2)
!36 = !DILocation(line: 6, column: 11, scope: !35)
!37 = !DILocation(line: 6, column: 7, scope: !35)
!38 = !DILocation(line: 6, column: 18, scope: !39)
!39 = distinct !DILexicalBlock(scope: !35, file: !1, line: 6, column: 2)
!40 = !DILocation(line: 6, column: 22, scope: !39)
!41 = !DILocation(line: 6, column: 20, scope: !39)
!42 = !DILocation(line: 6, column: 2, scope: !35)
!43 = !DILocalVariable(name: "x", scope: !44, file: !1, line: 7, type: !13)
!44 = distinct !DILexicalBlock(scope: !39, file: !1, line: 6, column: 37)
!45 = !DILocation(line: 7, column: 7, scope: !44)
!46 = !DILocation(line: 7, column: 11, scope: !44)
!47 = !DILocation(line: 8, column: 10, scope: !44)
!48 = !DILocation(line: 8, column: 7, scope: !44)
!49 = !DILocation(line: 9, column: 2, scope: !44)
!50 = !DILocation(line: 6, column: 33, scope: !39)
!51 = !DILocation(line: 6, column: 2, scope: !39)
!52 = distinct !{!52, !42, !53, !54}
!53 = !DILocation(line: 9, column: 2, scope: !35)
!54 = !{!"llvm.loop.mustprogress"}
!55 = !DILocation(line: 11, column: 2, scope: !10)
!56 = !DILocation(line: 12, column: 9, scope: !10)
!57 = !DILocation(line: 12, column: 2, scope: !10)
!58 = distinct !DISubprogram(name: "main", scope: !1, file: !1, line: 15, type: !59, scopeLine: 16, flags: DIFlagPrototyped, spFlags: DISPFlagDefinition, unit: !0, retainedNodes: !14)
!59 = !DISubroutineType(types: !60)
!60 = !{!13, !13, !61}
!61 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !62, size: 64)
!62 = !DIDerivedType(tag: DW_TAG_pointer_type, baseType: !63, size: 64)
!63 = !DIBasicType(name: "char", size: 8, encoding: DW_ATE_signed_char)
!64 = !DILocalVariable(name: "argc", arg: 1, scope: !58, file: !1, line: 15, type: !13)
!65 = !DILocation(line: 15, column: 15, scope: !58)
!66 = !DILocalVariable(name: "argv", arg: 2, scope: !58, file: !1, line: 15, type: !61)
!67 = !DILocation(line: 15, column: 27, scope: !58)
!68 = !DILocation(line: 17, column: 9, scope: !58)
!69 = !DILocation(line: 17, column: 2, scope: !58)
